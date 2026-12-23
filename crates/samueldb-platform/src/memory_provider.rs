//! Local volatile allocation handoff. This provider always retains the actual
//! Resource custody; cancellation/refusal disposes private backing before refund.
//! It cannot allocate via another host, spill, reopen, map or infer durability.

use crate::{ByteBuffer, ProviderEvidence, VolatileHost};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;

pub struct VolatileMemoryProvider<'host> {
    host: &'host VolatileHost,
}

impl<'host> VolatileMemoryProvider<'host> {
    pub(crate) const fn from_host(host: &'host VolatileHost) -> Self {
        Self { host }
    }

    pub fn evidence(&self) -> ProviderEvidence<'host> {
        ProviderEvidence::from_host(self.host)
    }

    /// The synchronous private owner allocation path. No data publication
    /// occurs, and the exact child reservation remains with the result.
    pub fn allocate<'grant>(
        &self,
        grant: &mut RequestGrant<'grant>,
        capacity: u64,
    ) -> Result<ByteBuffer<'grant>> {
        self.prepare(grant, capacity, false, false)?
            .transfer(self, false)
    }

    pub fn allocate_output<'grant>(
        &self,
        grant: &mut RequestGrant<'grant>,
        capacity: u64,
    ) -> Result<ByteBuffer<'grant>> {
        self.prepare(grant, capacity, true, false)?
            .transfer(self, false)
    }

    /// Prepare one private candidate. The associated exact Resource ticket
    /// moves with it; no substitute grant can be supplied at transfer.
    /// The owner supplies current cancellation evidence before preparation and
    /// again at transfer if its operation has a separate admission boundary.
    pub fn prepare<'grant>(
        &self,
        grant: &mut RequestGrant<'grant>,
        capacity: u64,
        output: bool,
        cancelled: bool,
    ) -> Result<MemoryCandidate<'host, 'grant>> {
        if cancelled {
            return Err(G1vError::refusal(
                ErrorCode::Cancelled,
                OperationPhase::Admission,
            ));
        }
        let buffer = ByteBuffer::allocate(grant, capacity, output)?;
        Ok(MemoryCandidate {
            original: self.host,
            buffer,
        })
    }
}

/// Owns private backing until a successful exact-host moved handoff.
/// It cannot expose a reader or publish an uncharged allocation.
pub struct MemoryCandidate<'host, 'grant> {
    original: &'host VolatileHost,
    buffer: ByteBuffer<'grant>,
}

impl<'host, 'grant> MemoryCandidate<'host, 'grant> {
    pub fn transfer(
        self,
        provider: &VolatileMemoryProvider<'_>,
        cancelled: bool,
    ) -> Result<ByteBuffer<'grant>> {
        if !core::ptr::eq(self.original, provider.host) {
            // self owns original backing; normal refusal drops only its ticket.
            return Err(G1vError::refusal(
                ErrorCode::Unavailable,
                OperationPhase::Admission,
            ));
        }
        if cancelled {
            return Err(G1vError::refusal(
                ErrorCode::Cancelled,
                OperationPhase::Admission,
            ));
        }
        Ok(self.buffer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Capability, HostDescriptor, HostIdentity};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

    fn host_pair() -> Option<(VolatileHost, VolatileHost)> {
        let d = HostDescriptor::local_volatile(HostIdentity::new([3; 16], 9, [4; 32]).unwrap());
        if !d.target_supported() {
            return None;
        }
        Some((
            VolatileHost::qualify(d, d, &[Capability::VolatileMemory]).unwrap(),
            VolatileHost::qualify(d, d, &[Capability::VolatileMemory]).unwrap(),
        ))
    }

    #[test]
    fn private_transfer_same_nominal_foreign_host_refused() {
        let Some((a, b)) = host_pair() else {
            return;
        };
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8)
            .with(Dimension::RetainedBytes, 8);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let c = a
            .memory_provider()
            .prepare(&mut g, 8, false, false)
            .unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), q);
        assert!(matches!(c.transfer(&b.memory_provider(), false),
            Err(e) if e.code() == ErrorCode::Unavailable));
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn cancellation_before_and_after_allocation_settles_original_charge_once() {
        let Some((host, _)) = host_pair() else {
            return;
        };
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8)
            .with(Dimension::RetainedBytes, 8);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let p = host.memory_provider();
        assert!(matches!(p.prepare(&mut g, 8, false, true),
            Err(e) if e.code() == ErrorCode::Cancelled));
        assert_eq!(g.held(), q);
        let c = p.prepare(&mut g, 8, false, false).unwrap();
        assert_eq!(g.held(), Quantities::ZERO);
        assert!(matches!(c.transfer(&p, true),
            Err(e) if e.code() == ErrorCode::Cancelled));
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        drop(g);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn unpublished_candidate_drop_and_zero_length_backing() {
        let Some((host, _)) = host_pair() else {
            return;
        };
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8)
            .with(Dimension::RetainedBytes, 8);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let p = host.memory_provider();
        let c = p.prepare(&mut g, 8, false, false).unwrap();
        drop(c);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        let empty = p.allocate_output(&mut g, 0).unwrap();
        assert_eq!(empty.actual_bytes(), 0);
        assert!(empty.is_empty());
        assert_eq!(empty.held(), Quantities::ZERO);
        drop(empty);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(all(
        target_arch = "x86_64",
        target_os = "linux",
        target_env = "gnu",
        target_pointer_width = "64"
    ))]
    #[test]
    fn equal_sized_candidates_on_distinct_ledgers_never_refund_each_other() {
        let (a, b) = host_pair().expect("selected native host must qualify");
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8)
            .with(Dimension::RetainedBytes, 8)
            .with(Dimension::OutputBytes, 8);
        let first = ResourceLedger::new(q);
        let second = ResourceLedger::new(q);
        let mut ga = first.admit(Estimate::known(q)).unwrap();
        let mut gb = second.admit(Estimate::known(q)).unwrap();
        let pa = a.memory_provider();
        let pb = b.memory_provider();
        let ca = pa.prepare(&mut ga, 8, true, false).unwrap();
        let cb = pb.prepare(&mut gb, 8, true, false).unwrap();
        assert_eq!(first.snapshot().unwrap().held(), q);
        assert_eq!(second.snapshot().unwrap().held(), q);
        // Both identity mismatch and cancellation are present. Foreign host
        // must not receive a handle; only the original candidate is drained.
        assert!(matches!(ca.transfer(&pb,true),Err(e) if e.code()==ErrorCode::Unavailable));
        assert_eq!(first.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(second.snapshot().unwrap().held(), q);
        // Exact same-sized independent owner remains eligible for its own
        // transfer, and retains every resource dimension until actual drop.
        let delivered = cb.transfer(&pb, false).unwrap();
        assert!(!delivered.same_ledger(&ga));
        assert!(delivered.same_ledger(&gb));
        assert_eq!(delivered.held(), q);
        assert_eq!(second.snapshot().unwrap().held(), q);
        drop(delivered);
        assert_eq!(second.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(first.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn positive_exact_output_move_and_borrow_retains_charge() {
        let Some((host, _)) = host_pair() else {
            return;
        };
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 8)
            .with(Dimension::RetainedBytes, 8)
            .with(Dimension::OutputBytes, 8);
        let owner = ResourceLedger::new(q);
        let mut g = owner.admit(Estimate::known(q)).unwrap();
        let p = host.memory_provider();
        let mut b = p.allocate_output(&mut g, 8).unwrap();
        assert!(b.same_ledger(&g));
        b.try_extend_from_slice(b"abc").unwrap();
        drop(g);
        let borrowed = b.as_slice();
        assert_eq!(borrowed, b"abc");
        assert_eq!(owner.snapshot().unwrap().held(), q);
        drop(b);
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
