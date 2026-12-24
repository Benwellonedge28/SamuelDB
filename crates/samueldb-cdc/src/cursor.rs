//! Private scanned frontier distinct from inert acknowledged candidate.
use crate::{step, AtomicBool, RequestGrant, Result, Scope};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScanKind {
    Nonmatch,
    Visible { batch: [u8; 32] },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScanObservation {
    pub scope: Scope,
    pub lease: u64,
    pub predecessor: u64,
    pub position: u64,
    pub complete_committed: bool,
    pub kind: ScanKind,
    pub span_complete: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AckObservation {
    pub scope: Scope,
    pub lease: u64,
    pub position: u64,
    pub batch: [u8; 32],
    pub whole_receipt: bool,
    pub span_from: u64,
    pub span_complete: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CursorDisposition {
    Advanced,
    Existing,
    Gap,
    Refused,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FixtureCursor {
    scope: Scope,
    lease: u64,
    ack: u64,
    scanned: u64,
    visible: Option<(u64, [u8; 32], bool)>,
    last_ack: Option<(u64, [u8; 32], u64)>,
}
impl FixtureCursor {
    pub fn new(scope: Scope, lease: u64, ack: u64) -> Option<Self> {
        (lease > 0 && scope.subscription != [0; 16]).then_some(Self {
            scope,
            lease,
            ack,
            scanned: ack,
            visible: None,
            last_ack: None,
        })
    }
    pub fn acknowledged(&self) -> u64 {
        self.ack
    }
    pub fn scanned(&self) -> u64 {
        self.scanned
    }
    pub fn scan(
        &mut self,
        o: ScanObservation,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<CursorDisposition> {
        step(g, c, 6)?;
        if o.scope != self.scope || o.lease != self.lease {
            return Ok(CursorDisposition::Refused);
        }
        if o.predecessor != self.scanned
            || o.position <= o.predecessor
            || !o.complete_committed
            || !o.span_complete
        {
            return Ok(CursorDisposition::Gap);
        }
        if let ScanKind::Visible { batch } = o.kind {
            if batch == [0; 32] || self.visible.is_some() {
                return Ok(CursorDisposition::Refused);
            }
            step(g, c, 1)?;
            self.visible = Some((o.position, batch, o.span_complete));
        }
        self.scanned = o.position;
        Ok(CursorDisposition::Advanced)
    }
    pub fn acknowledge(
        &mut self,
        o: AckObservation,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<CursorDisposition> {
        step(g, c, 5)?;
        if o.scope != self.scope || o.lease != self.lease {
            return Ok(CursorDisposition::Refused);
        }
        if self.last_ack == Some((o.position, o.batch, o.span_from))
            && o.whole_receipt
            && o.span_complete
        {
            return Ok(CursorDisposition::Existing);
        }
        if self.visible != Some((o.position, o.batch, true)) || !o.whole_receipt {
            return Ok(CursorDisposition::Refused);
        }
        if o.span_from != self.ack || !o.span_complete {
            return Ok(CursorDisposition::Gap);
        }
        step(g, c, 1)?;
        self.ack = o.position;
        self.last_ack = Some((o.position, o.batch, o.span_from));
        self.visible = None;
        Ok(CursorDisposition::Advanced)
    }
}
