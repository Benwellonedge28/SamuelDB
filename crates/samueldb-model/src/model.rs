//! Exact typed native intents/results. Transaction supplies opaque cursor C;
//! no interpretation, comparison or cursor issuance here.
#[cfg(feature = "private-staging-row-recovery-fixture")]
use crate::CheckedBytes;
use crate::{CheckedText, CreationSpec, DeclaredType, FieldDeclaration, ObjectRef, Record, Value};
use core::cmp::Ordering;
use samueldb_core::{ChargedBuffer, RequestGrant};
use samueldb_error::Result;
use samueldb_types::TypeDescriptor;

/// The original canonical value carrier with owner key-role validation.
pub type Key<'a> = Value<'a>;

// Preserve inline original typed ownership; boxing would allocate uncharged
// backing or require another fallible boundary in the existing carrier.
#[allow(clippy::large_enum_variant)]
pub enum RowOrValue<'p, 'a> {
    Row(Record<'p, 'a>),
    Value(Value<'a>),
}
pub struct Range<'a> {
    lower: Key<'a>,
    upper: Key<'a>,
}
impl<'a> Range<'a> {
    pub fn new(lower: Key<'a>, upper: Key<'a>) -> Self {
        Self { lower, upper }
    }
    pub fn lower(&self) -> &Key<'a> {
        &self.lower
    }
    pub fn upper(&self) -> &Key<'a> {
        &self.upper
    }
    pub fn validate(&self, key: TypeDescriptor, g: &mut RequestGrant<'a>) -> Result<Ordering> {
        if !self.lower.same_ledger(g) || !self.upper.same_ledger(g) {
            return Err(crate::invalid());
        }
        let ord = crate::compare_keys(key, &self.lower, &self.upper, g)?;
        if ord == Ordering::Greater {
            return Err(crate::invalid());
        }
        Ok(ord)
    }
}
// Fixed-size native stack carrier; variable backing retains owner charges.
// No hidden, infallible boxed allocation to reduce enum variant size.
#[allow(clippy::large_enum_variant)]
pub enum G1vReadRequest<'p, 'a, C> {
    Get {
        object: ObjectRef<'p, 'a>,
        key: Key<'a>,
    },
    Scan {
        object: ObjectRef<'p, 'a>,
        range: Range<'a>,
        requested_page_size: u64,
        continuation: Option<C>,
    },
}
/// Charged request-owned copy of exact original Catalog declaration inputs.
/// Does not allocate ObjectID/FieldID or replace catalog preflight. A
/// short-lived caller name can be copied before EnginePort dispatch.
pub struct OwnedCreationSpec<'a> {
    name: CheckedText<'a>,
    shape: CreationShape<'a>,
}
struct OwnedField<'a> {
    name: CheckedText<'a>,
    declared: DeclaredType,
    nullable: bool,
    primary: bool,
}
enum CreationShape<'a> {
    Relation(ChargedBuffer<'a, Vec<OwnedField<'a>>>),
    Kv {
        key: DeclaredType,
        value: DeclaredType,
    },
}
impl<'a> OwnedCreationSpec<'a> {
    pub fn copy_from(spec: CreationSpec<'_>, g: &mut RequestGrant<'a>) -> Result<Self> {
        match spec {
            CreationSpec::Relation { name, fields } => {
                let count = u64::try_from(fields.len()).map_err(|_| crate::exhausted())?;
                samueldb_schema::RelationSpec::check_input_extent(fields, name.len(), g)?;
                let name = CheckedText::from_str(name, g)?;
                let mut out = g.try_retained_vector::<OwnedField<'a>>(count)?;
                for f in fields {
                    let name = CheckedText::from_str(f.name(), g)?;
                    let field = OwnedField {
                        name,
                        declared: f.declared(),
                        nullable: f.nullable(),
                        primary: f.primary(),
                    };
                    out.try_push_owned(field).map_err(|_| crate::exhausted())?;
                }
                Ok(Self {
                    name,
                    shape: CreationShape::Relation(out),
                })
            }
            CreationSpec::Kv { name, key, value } => Ok(Self {
                name: CheckedText::from_str(name, g)?,
                shape: CreationShape::Kv { key, value },
            }),
        }
    }
    pub fn kind(&self) -> crate::ModelKind {
        match self.shape {
            CreationShape::Relation(_) => crate::ModelKind::Relation,
            CreationShape::Kv { .. } => crate::ModelKind::Kv,
        }
    }
    /// Recreate exactly the original borrowed owner declaration for one
    /// bounded synchronous invocation. Charged field-reference backing cannot
    /// escape this call and carries no live owner authority.
    pub fn with_borrowed<T>(
        &self,
        g: &mut RequestGrant<'a>,
        use_spec: impl for<'s> FnOnce(CreationSpec<'s>, &mut RequestGrant<'a>) -> Result<T>,
    ) -> Result<T> {
        if !self.name.same_ledger(g) {
            return Err(crate::denied());
        }
        let name = self.name.as_str(g)?;
        match &self.shape {
            CreationShape::Kv { key, value } => use_spec(
                CreationSpec::Kv {
                    name,
                    key: *key,
                    value: *value,
                },
                g,
            ),
            CreationShape::Relation(fields) => {
                if !fields.same_ledger(g) {
                    return Err(crate::denied());
                }
                let count =
                    u64::try_from(fields.as_slice().len()).map_err(|_| crate::exhausted())?;
                let mut borrowed = g.try_retained_vector::<FieldDeclaration<'_>>(count)?;
                for f in fields.as_slice() {
                    g.consume_work(1)?;
                    let decl = FieldDeclaration::new(
                        f.name.as_str(g)?,
                        f.declared,
                        f.nullable,
                        f.primary,
                    )?;
                    borrowed.try_push(decl)?;
                }
                use_spec(
                    CreationSpec::Relation {
                        name,
                        fields: borrowed.as_slice(),
                    },
                    g,
                )
            }
        }
    }
}
// Preserve inline original typed ownership; boxing would allocate uncharged
// backing or require another fallible boundary in the existing carrier.
#[allow(clippy::large_enum_variant)]
pub enum G1vWriteRequest<'p, 'a, C> {
    CreateRelation {
        spec: OwnedCreationSpec<'a>,
        expected_epoch: u64,
    },
    CreateKV {
        spec: OwnedCreationSpec<'a>,
        expected_epoch: u64,
    },
    Put {
        object: ObjectRef<'p, 'a>,
        key: Key<'a>,
        row_or_value: RowOrValue<'p, 'a>,
    },
    Delete {
        object: ObjectRef<'p, 'a>,
        key: Key<'a>,
    },
    Get {
        object: ObjectRef<'p, 'a>,
        key: Key<'a>,
    },
    Scan {
        object: ObjectRef<'p, 'a>,
        range: Range<'a>,
        requested_page_size: u64,
        continuation: Option<C>,
    },
}
impl<'p, 'a, C> G1vWriteRequest<'p, 'a, C> {
    /// Ensure a mismatched DDL kind refuses; actual declaration and all staging
    /// checks belong to catalog and transaction. No implicit DDL alternative.
    pub fn check_creation_kind(&self) -> Result<()> {
        match self {
            Self::CreateRelation { spec, .. } if spec.kind() == crate::ModelKind::Relation => {
                Ok(())
            }
            Self::CreateKV { spec, .. } if spec.kind() == crate::ModelKind::Kv => Ok(()),
            Self::CreateRelation { .. } | Self::CreateKV { .. } => Err(crate::invalid()),
            _ => Err(crate::unsupported()),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Visibility {
    Committed(u64),
    Staged,
}
/// Inert owner-supplied observed cut; current pin and writer identity remain
/// coordinator requirements. A staged observation can never satisfy Reader.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadCut {
    Reader {
        frontier: u64,
    },
    Writer {
        base_frontier: u64,
        overlay_generation: u64,
    },
}
impl ReadCut {
    pub(crate) fn validate(self, v: Visibility) -> Result<()> {
        match (self, v) {
            (Self::Reader { frontier }, Visibility::Committed(pos))
                if pos > 0 && pos <= frontier =>
            {
                Ok(())
            }
            (Self::Writer { base_frontier, .. }, Visibility::Committed(pos))
                if pos > 0 && pos <= base_frontier =>
            {
                Ok(())
            }
            (
                Self::Writer {
                    overlay_generation, ..
                },
                Visibility::Staged,
            ) if overlay_generation > 0 => Ok(()),
            _ => Err(crate::invalid()),
        }
    }
}

/// The model does not expose independent constructor of validated entries.
pub struct Entry<'p, 'a> {
    pub(crate) key: Key<'a>,
    pub(crate) row_or_value: RowOrValue<'p, 'a>,
    pub(crate) visibility: Visibility,
}
impl<'p, 'a> Entry<'p, 'a> {
    pub const fn key(&self) -> &Key<'a> {
        &self.key
    }
    pub const fn value(&self) -> &RowOrValue<'p, 'a> {
        &self.row_or_value
    }
    pub const fn visibility(&self) -> Visibility {
        self.visibility
    }
    pub fn into_parts(self) -> (Key<'a>, RowOrValue<'p, 'a>, Visibility) {
        (self.key, self.row_or_value, self.visibility)
    }
}
pub enum PageTerminal<C> {
    Complete,
    More(C),
}
pub struct Page<'p, 'a, C> {
    pub(crate) entries: ChargedBuffer<'a, Vec<Entry<'p, 'a>>>,
    pub(crate) terminal: PageTerminal<C>,
}
impl<'p, 'a, C> Page<'p, 'a, C> {
    pub fn entries(&self) -> &[Entry<'p, 'a>] {
        self.entries.as_slice()
    }
    pub fn terminal(&self) -> &PageTerminal<C> {
        &self.terminal
    }
    pub fn into_parts(self) -> (ChargedBuffer<'a, Vec<Entry<'p, 'a>>>, PageTerminal<C>) {
        (self.entries, self.terminal)
    }
}

/// No independent successful staged receipt or commit authority. The
/// transaction owner supplies exact operation-local effect and generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StagedEffect {
    effect: u64,
    overlay_generation: u64,
}
impl StagedEffect {
    pub fn from_owner_observation(effect: u64, overlay_generation: u64) -> Result<Self> {
        if effect == 0 || overlay_generation == 0 {
            return Err(crate::invalid());
        }
        Ok(Self {
            effect,
            overlay_generation,
        })
    }
    pub const fn effect(self) -> u64 {
        self.effect
    }
    pub const fn overlay_generation(self) -> u64 {
        self.overlay_generation
    }
}
/// A read-only public result cannot contain a writer-staged observation.
/// Validation never manufactures a cut: real proof remains the owner gate.
pub struct CommittedEntry<'p, 'a>(Entry<'p, 'a>);
impl<'p, 'a> CommittedEntry<'p, 'a> {
    pub fn from_checked(entry: Entry<'p, 'a>, frontier: u64) -> Result<Self> {
        ReadCut::Reader { frontier }.validate(entry.visibility())?;
        Ok(Self(entry))
    }
    pub fn entry(&self) -> &Entry<'p, 'a> {
        &self.0
    }
    pub fn into_entry(self) -> Entry<'p, 'a> {
        self.0
    }
}
pub struct CommittedPage<'p, 'a, C>(Page<'p, 'a, C>);
impl<'p, 'a, C> CommittedPage<'p, 'a, C> {
    pub fn from_checked(
        page: Page<'p, 'a, C>,
        frontier: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !page.entries.same_ledger(g) {
            return Err(crate::denied());
        }
        for entry in page.entries() {
            g.consume_work(1)?;
            ReadCut::Reader { frontier }.validate(entry.visibility())?;
        }
        Ok(Self(page))
    }
    pub fn entries(&self) -> &[Entry<'p, 'a>] {
        self.0.entries()
    }
    pub fn terminal(&self) -> &PageTerminal<C> {
        self.0.terminal()
    }
    pub fn into_page(self) -> Page<'p, 'a, C> {
        self.0
    }
}
// Fixed-size native stack carrier; variable backing retains owner charges.
// No hidden, infallible boxed allocation to reduce enum variant size.
#[allow(clippy::large_enum_variant)]
pub enum G1vReadResult<'p, 'a, C> {
    Found(CommittedEntry<'p, 'a>),
    NotFound,
    Page(CommittedPage<'p, 'a, C>),
}
// Fixed-size native stack carrier; variable backing retains owner charges.
// No hidden, infallible boxed allocation to reduce enum variant size.
#[allow(clippy::large_enum_variant)]
pub enum G1vWriteResult<'p, 'a, C> {
    Found(Entry<'p, 'a>),
    NotFound,
    Page(Page<'p, 'a, C>),
    Staged(StagedEffect),
}

/// Exact positional complete input to the narrow durable Model candidate.
/// Each cell belongs to the current attempt; this does not authorize an object.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy)]
pub enum DurableRowInput<'v, 'a> {
    Kv(&'v Value<'a>),
    Relation(&'v [Value<'a>]),
}
/// Retained typed value backing. A private tombstone is separate from Null.
#[cfg(feature = "d1c-id1")]
#[allow(clippy::large_enum_variant)] // No uncharged heap allocation.
pub enum DurablePrivateRow<'a> {
    Kv(Value<'a>),
    Relation(ChargedBuffer<'a, Vec<Value<'a>>>),
}
#[cfg(feature = "d1c-id1")]
impl DurablePrivateRow<'_> {
    fn retain_unresolved(&mut self) {
        match self {
            Self::Kv(v) => v.retain_unresolved(),
            Self::Relation(rows) => {
                for v in rows.as_mut_slice() {
                    v.retain_unresolved();
                }
                rows.retain_unresolved();
            }
        }
    }
    fn release_checked(self) -> Result<()> {
        match self {
            Self::Kv(v) => v.release_checked(),
            Self::Relation(mut rows) => {
                let mut status = Ok(());
                while let Some(v) = rows.swap_remove_owned(0) {
                    let observed = v.release_checked();
                    if status.is_ok() {
                        status = observed;
                    }
                }
                status.and(rows.release_checked())
            }
        }
    }
}

/// One immutable candidate version. No public construction from raw positions.
#[cfg(feature = "d1c-id1")]
struct DurablePrivateVersion<'a> {
    object: [u8; 16],
    key: Value<'a>,
    row: Option<DurablePrivateRow<'a>>,
    position: u64,
    old: Option<u64>,
}
#[cfg(feature = "d1c-id1")]
impl DurablePrivateVersion<'_> {
    fn retain_unresolved(&mut self) {
        self.key.retain_unresolved();
        if let Some(row) = self.row.as_mut() {
            row.retain_unresolved();
        }
    }
    fn release_checked(self) -> Result<()> {
        let settled = self.key.release_checked();
        settled.and(self.row.map_or(Ok(()), DurablePrivateRow::release_checked))
    }
}
/// Borrowed historical candidate result. Not a durable query result.
#[cfg(feature = "d1c-id1")]
pub struct DurableHistoricalRow<'v, 'a>(&'v DurablePrivateVersion<'a>);
#[cfg(feature = "d1c-id1")]
impl<'a> DurableHistoricalRow<'_, 'a> {
    pub fn position(&self) -> u64 {
        self.0.position
    }
    pub fn key(&self) -> &Value<'a> {
        &self.0.key
    }
    pub fn old_position(&self) -> Option<u64> {
        self.0.old
    }
    pub fn row(&self) -> Option<&DurablePrivateRow<'a>> {
        self.0.row.as_ref()
    }
}

/// A bounded ordered private selection of actual live versions at one cut.
/// All borrowed rows remain tied to the exact owner history and operation.
/// This is not a public result, a pin or an opaque authenticated cursor.
#[cfg(feature = "d1c-id1")]
pub struct DurablePrivateRange<'v, 'a> {
    rows: ChargedBuffer<'a, Vec<DurableHistoricalRow<'v, 'a>>>,
    has_more: bool,
}
#[cfg(feature = "d1c-id1")]
impl<'v, 'a> DurablePrivateRange<'v, 'a> {
    pub fn rows(&self) -> &[DurableHistoricalRow<'v, 'a>] {
        self.rows.as_slice()
    }
    pub const fn has_more(&self) -> bool {
        self.has_more
    }
    /// Settle the outer borrowed-reference buffer; row backing stays Model-owned.
    pub fn release_checked(self) -> Result<()> {
        self.rows.release_checked()
    }
}

/// Fixed-catalog private candidate history. Consume one exact retained
/// Catalog inventory to exclude catalog changes during this lane. Starting
/// rowlessness and candidate installations do not prove a recovered or live
/// durable store. Transaction/MVCC/Storage still own actual admission,
/// coherent visibility, durability, pin retention and publication.
#[cfg(feature = "d1c-id1")]
pub struct DurableModelHistory<'h, 'a> {
    catalog: samueldb_catalog::DurableCatalogCandidate<'h, 'a>,
    base: u64,
    frontier: u64,
    // Negative-only local fence: uncertain custody can never reopen this candidate.
    unresolved: bool,
    rows: ChargedBuffer<'a, Vec<DurablePrivateVersion<'a>>>,
}
/// Prepaid private row append, borrowing the exact history and current attempt.
/// No owner terminal proof and no publication of a durable query result.
#[cfg(feature = "d1c-id1")]
pub struct DurableRowAppend<'s, 'h, 'p, 'a> {
    root: &'s mut DurableModelHistory<'h, 'a>,
    attempt: &'s samueldb_core::context::DurableAttempt<'p, 'a>,
    entry: DurablePrivateVersion<'a>,
}
#[cfg(feature = "d1c-id1")]
impl<'a> DurableRowAppend<'_, '_, '_, 'a> {
    pub fn position(&self) -> u64 {
        self.entry.position
    }
    pub fn discard_before_submission(self) -> Result<()> {
        self.entry.release_checked()
    }
    /// Only private installation with a prepaid slot. There was no physical
    /// submission; on a refusal return the exact error and settle custody.
    pub fn install_private(self) -> Result<()> {
        if self.root.unresolved {
            self.entry.release_checked()?;
            return Err(crate::denied());
        }
        if let Err(e) = self.attempt.validate_current() {
            self.entry.release_checked()?;
            return Err(e);
        }
        let position = self.entry.position;
        if let Err(entry) = self.root.rows.try_push_owned(self.entry) {
            entry.release_checked()?;
            return Err(crate::exhausted());
        }
        self.root.frontier = position;
        Ok(())
    }
}

/// One typed selected row effect, borrowed from the exact current attempt.
/// Physical ordering and canonical bytes belong to Transaction/Encoding.
#[cfg(feature = "d1c-id1")]
pub struct DurableRowMutation<'v, 'a> {
    pub object: [u8; 16],
    pub key: &'v Value<'a>,
    pub expected_old: Option<u64>,
    pub input: Option<DurableRowInput<'v, 'a>>,
}
#[cfg(feature = "d1c-id1")]
pub struct DurableRowMutationView<'v, 'a>(&'v DurablePrivateVersion<'a>);
#[cfg(feature = "d1c-id1")]
impl<'a> DurableRowMutationView<'_, 'a> {
    pub fn object(&self) -> [u8; 16] {
        self.0.object
    }
    pub fn key(&self) -> &Value<'a> {
        &self.0.key
    }
    pub fn old_position(&self) -> Option<u64> {
        self.0.old
    }
    pub fn row(&self) -> Option<&DurablePrivateRow<'a>> {
        self.0.row.as_ref()
    }
    pub fn position(&self) -> u64 {
        self.0.position
    }
}
/// Detached empty original staging envelope after entire private install.
/// Settle outside the logical install; a cleanup refusal is not a rollback.
#[cfg(feature = "d1c-id1")]
pub struct DurableBatchDisposal<'a>(ChargedBuffer<'a, Vec<DurablePrivateVersion<'a>>>);
#[cfg(feature = "d1c-id1")]
impl DurableBatchDisposal<'_> {
    pub fn release_checked(self) -> Result<()> {
        self.0.release_checked()
    }
}
#[cfg(feature = "d1c-id1")]
fn release_private_versions(
    mut entries: ChargedBuffer<'_, Vec<DurablePrivateVersion<'_>>>,
) -> Result<()> {
    let mut status = Ok(());
    while let Some(entry) = entries.swap_remove_owned(0) {
        let observed = entry.release_checked();
        if status.is_ok() {
            status = observed;
        }
    }
    status.and(entries.release_checked())
}
/// One preallocated atomic private row batch. Exact original attempt and
/// exclusive history borrow, all entries share one checked successor.
#[cfg(feature = "d1c-id1")]
pub struct DurableRowBatchAppend<'s, 'h, 'p, 'a> {
    root: &'s mut DurableModelHistory<'h, 'a>,
    attempt: &'s samueldb_core::context::DurableAttempt<'p, 'a>,
    entries: ChargedBuffer<'a, Vec<DurablePrivateVersion<'a>>>,
    position: u64,
}
#[cfg(feature = "d1c-id1")]
impl<'a> DurableRowBatchAppend<'_, '_, '_, 'a> {
    pub fn position(&self) -> u64 {
        self.position
    }
    pub fn count(&self) -> usize {
        self.entries.as_slice().len()
    }
    pub fn mutation(&self, index: usize) -> Option<DurableRowMutationView<'_, 'a>> {
        self.entries
            .as_slice()
            .get(index)
            .map(DurableRowMutationView)
    }
    pub fn discard_before_submission(self) -> Result<()> {
        release_private_versions(self.entries)
    }
    /// All initialized exact entries transfer into prepaid backing in one
    /// checked move; any refusal before that transfer retains original root.
    /// No physical WAL, durable proof or public query publication here.
    pub fn install_private(self, g: &mut RequestGrant<'a>) -> Result<DurableBatchDisposal<'a>> {
        match self.try_install_private(g) {
            Ok(disposal) => Ok(disposal),
            Err((e, original)) => {
                original.discard_before_submission()?;
                Err(e)
            }
        }
    }
    /// Coordinator branch after independently established native terminal
    /// evidence. On a pre-move refusal return the exact original prepaid
    /// token so caller can retain unresolved instead of synthesizing abort.
    #[allow(clippy::result_large_err)] // Preserve original charged custody, no Box.
    pub fn try_install_private(
        mut self,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<DurableBatchDisposal<'a>, (samueldb_error::G1vError, Self)> {
        if let Err(e) = self.root.validate_private(self.attempt, g) {
            return Err((e, self));
        }
        if let Err(e) = self.entries.move_all_into(&mut self.root.rows, g) {
            return Err((e, self));
        }
        self.root.frontier = self.position;
        Ok(DurableBatchDisposal(self.entries))
    }
    /// After possible submission, fence the original root and every exact
    /// charged candidate member. No automatic refund or abort inference.
    pub fn retain_unresolved(mut self) {
        self.root.retain_unresolved();
        for entry in self.entries.as_mut_slice() {
            entry.retain_unresolved();
        }
        self.entries.retain_unresolved();
    }
}

#[cfg(feature = "d1c-id1")]
impl<'h, 'a> DurableModelHistory<'h, 'a> {
    #[allow(clippy::result_large_err)] // Return original prepaid root without hidden allocation.
    pub fn empty_private(
        catalog: samueldb_catalog::DurableCatalogCandidate<'h, 'a>,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        capacity: u64,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<
        Self,
        (
            samueldb_error::G1vError,
            samueldb_catalog::DurableCatalogCandidate<'h, 'a>,
        ),
    > {
        if let Err(e) = catalog.validate_private(attempt, g) {
            return Err((e, catalog));
        }
        let (base, _, _) = catalog.coordinates();
        match g.try_retained_vector(capacity) {
            Ok(rows) => Ok(Self {
                catalog,
                base,
                frontier: base,
                unresolved: false,
                rows,
            }),
            Err(e) => Err((e, catalog)),
        }
    }
    pub const fn candidate_frontier(&self) -> u64 {
        self.frontier
    }
    fn validate_private(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        if self.unresolved {
            return Err(crate::denied());
        }
        self.catalog.validate_private(attempt, g)?;
        if !self.rows.same_ledger(g) {
            return Err(crate::denied());
        }
        Ok(())
    }
    fn check_cancel(cancel: Option<&core::sync::atomic::AtomicBool>) -> Result<()> {
        if cancel.is_some_and(|c| c.load(core::sync::atomic::Ordering::Acquire)) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Cancelled,
                samueldb_error::OperationPhase::Validation,
            ));
        }
        Ok(())
    }
    fn key_domain(
        shape: &samueldb_catalog::DurablePreparedShape<'_>,
        g: &mut RequestGrant<'a>,
        cancel: Option<&core::sync::atomic::AtomicBool>,
    ) -> Result<DeclaredType> {
        Self::check_cancel(cancel)?;
        use samueldb_catalog::DurablePreparedShape;
        match shape {
            DurablePreparedShape::Kv { key, .. } => Ok(*key),
            DurablePreparedShape::Relation(fields) => {
                let mut primary = None;
                for field in fields.as_slice() {
                    Self::check_cancel(cancel)?;
                    g.consume_work(1)?;
                    let spec = field.spec();
                    if spec.primary() {
                        if primary.is_some() || spec.nullable() || !spec.declared().supports_key() {
                            return Err(crate::invalid());
                        }
                        primary = Some(spec.declared());
                    }
                }
                Self::check_cancel(cancel)?;
                primary.ok_or_else(crate::invalid)
            }
        }
    }
    fn lookup_version<'v>(
        &'v self,
        descriptor: &samueldb_types::DurableTypeDescriptor<'_, '_, 'a>,
        cut: u64,
        id: [u8; 16],
        key: &Value<'a>,
        g: &mut RequestGrant<'a>,
        cancel: Option<&core::sync::atomic::AtomicBool>,
    ) -> Result<Option<&'v DurablePrivateVersion<'a>>> {
        use samueldb_types::compare_retained_durable_key;
        // Atomic private installs append in increasing position order, and
        // each batch forbids duplicate object+key. First reverse match is the
        // exact latest member; no older key comparison or allocation needed.
        for entry in self.rows.as_slice().iter().rev() {
            Self::check_cancel(cancel)?;
            descriptor.revalidate(g)?;
            g.consume_work(1)?;
            if entry.object == id
                && entry.position <= cut
                && compare_retained_durable_key(descriptor, &entry.key, key, g)? == Ordering::Equal
            {
                Self::check_cancel(cancel)?;
                return Ok(Some(entry));
            }
        }
        Self::check_cancel(cancel)?;
        Ok(None)
    }
    /// Read an exact historical version (including its tombstone, if any).
    /// No stale/future/foreign cut or object proof is inferred from numbers.
    /// This is an inert owner-local candidate, never a public query endpoint.
    pub fn candidate_at<'v>(
        &'v self,
        attempt: &'v samueldb_core::context::DurableAttempt<'_, 'a>,
        cut: u64,
        id: [u8; 16],
        key: &Value<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Option<DurableHistoricalRow<'v, 'a>>> {
        self.candidate_at_checked(attempt, cut, id, key, g, None)
    }
    /// Cancellable private exact point lookup. The selected descriptor and
    /// retained key walk both check cancellation. Not public result release.
    pub fn candidate_at_with_cancel<'v>(
        &'v self,
        attempt: &'v samueldb_core::context::DurableAttempt<'_, 'a>,
        cut: u64,
        id: [u8; 16],
        key: &Value<'a>,
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<Option<DurableHistoricalRow<'v, 'a>>> {
        self.candidate_at_checked(attempt, cut, id, key, g, Some(cancel))
    }
    fn candidate_at_checked<'v>(
        &'v self,
        attempt: &'v samueldb_core::context::DurableAttempt<'_, 'a>,
        cut: u64,
        id: [u8; 16],
        key: &Value<'a>,
        g: &mut RequestGrant<'a>,
        cancel: Option<&core::sync::atomic::AtomicBool>,
    ) -> Result<Option<DurableHistoricalRow<'v, 'a>>> {
        Self::check_cancel(cancel)?;
        self.validate_private(attempt, g)?;
        if cut < self.base || cut > self.frontier {
            return Err(crate::denied());
        }
        let object = match cancel {
            Some(c) => self
                .catalog
                .candidate_at_with_cancel(attempt, self.base, id, g, c)?,
            None => self.catalog.candidate_at(attempt, self.base, id, g)?,
        }
        .ok_or_else(crate::denied)?;
        object.validate_private(attempt, g)?;
        let kd = samueldb_types::DurableTypeDescriptor::bind(
            attempt,
            Self::key_domain(object.shape(), g, cancel)?,
            samueldb_types::TypeRole::Key,
        )?;
        samueldb_types::validate_durable_key(&kd, key, g)?;
        let result = self
            .lookup_version(&kd, cut, id, key, g, cancel)?
            .map(DurableHistoricalRow);
        Self::check_cancel(cancel)?;
        self.validate_private(attempt, g)?;
        Ok(result)
    }
    /// Select up to the requested positive page size in exact declared key
    /// order from one immutable owner-local cut. Lower is inclusive, upper
    /// exclusive, and `after` strictly exclusive. `after` is a caller-checked
    /// continuation input, not an issued or validated cursor. No allocation
    /// sized by all historical keys and no public read authority are inferred.
    #[allow(clippy::too_many_arguments)]
    pub fn range_private<'v>(
        &'v self,
        attempt: &'v samueldb_core::context::DurableAttempt<'_, 'a>,
        cut: u64,
        id: [u8; 16],
        lower: Option<&Value<'a>>,
        upper: Option<&Value<'a>>,
        after: Option<&Value<'a>>,
        page_size: u64,
        g: &mut RequestGrant<'a>,
        cancel: &core::sync::atomic::AtomicBool,
    ) -> Result<DurablePrivateRange<'v, 'a>> {
        use samueldb_types::{
            compare_durable_keys, compare_retained_durable_key, compare_retained_durable_keys,
            validate_durable_key, DurableTypeDescriptor, TypeRole,
        };
        let current = |grant: &RequestGrant<'a>| -> Result<()> {
            Self::check_cancel(Some(cancel))?;
            self.validate_private(attempt, grant)
        };
        current(g)?;
        if cut < self.base || cut > self.frontier {
            return Err(crate::denied());
        }
        if page_size == 0 {
            return Err(crate::invalid());
        }
        // A page need never retain more references than actual history
        // members. This is an allocation bound, not a semantic row limit.
        let history_count =
            u64::try_from(self.rows.as_slice().len()).map_err(|_| crate::exhausted())?;
        let capacity = page_size.min(history_count);
        let page = usize::try_from(capacity).map_err(|_| crate::exhausted())?;
        let object = self
            .catalog
            .candidate_at_with_cancel(attempt, self.base, id, g, cancel)?
            .ok_or_else(crate::denied)?;
        object.validate_private(attempt, g)?;
        let kd = DurableTypeDescriptor::bind(
            attempt,
            Self::key_domain(object.shape(), g, Some(cancel))?,
            TypeRole::Key,
        )?;
        for bound in [lower, upper, after].into_iter().flatten() {
            current(g)?;
            validate_durable_key(&kd, bound, g)?;
        }
        let equal_range = match (lower, upper) {
            (Some(lo), Some(hi)) => match compare_durable_keys(&kd, lo, hi, g)? {
                Ordering::Greater => return Err(crate::invalid()),
                Ordering::Equal => true,
                Ordering::Less => false,
            },
            _ => false,
        };
        if let Some(last) = after {
            if let Some(lo) = lower {
                if compare_durable_keys(&kd, last, lo, g)? == Ordering::Less {
                    return Err(crate::invalid());
                }
            }
            if let Some(hi) = upper {
                if compare_durable_keys(&kd, last, hi, g)? != Ordering::Less {
                    return Err(crate::invalid());
                }
            }
        }
        // Only the requested page can be retained; for equality no backing
        // member is needed. Allocation is prepaid and fallible, not a limit.
        let capacity = if equal_range { 0 } else { capacity };
        let mut rows: ChargedBuffer<'a, Vec<DurableHistoricalRow<'v, 'a>>> =
            g.try_retained_vector(capacity)?;
        let mut has_more = false;
        let result = (|| -> Result<()> {
            if equal_range {
                return current(g);
            }
            let all = self.rows.as_slice();
            for (index, entry) in all.iter().enumerate() {
                current(g)?;
                g.consume_work(1)?;
                // All positions are monotonically appended. Once past this
                // cut no later member can contribute to this page.
                if entry.position > cut {
                    break;
                }
                if entry.object != id || entry.row.is_none() {
                    continue;
                }
                if let Some(lo) = lower {
                    if compare_retained_durable_key(&kd, &entry.key, lo, g)? == Ordering::Less {
                        continue;
                    }
                }
                if let Some(hi) = upper {
                    if compare_retained_durable_key(&kd, &entry.key, hi, g)? != Ordering::Less {
                        continue;
                    }
                }
                if let Some(last) = after {
                    if compare_retained_durable_key(&kd, &entry.key, last, g)? != Ordering::Greater
                    {
                        continue;
                    }
                }
                // Latest at cut wins even for a tombstone. Later physical
                // positions past the selected cut cannot suppress an old row.
                let mut superseded = false;
                for newer in &all[index + 1..] {
                    current(g)?;
                    g.consume_work(1)?;
                    if newer.position > cut {
                        break;
                    }
                    if newer.object == id
                        && compare_retained_durable_keys(&kd, &entry.key, &newer.key, g)?
                            == Ordering::Equal
                    {
                        superseded = true;
                        break;
                    }
                }
                if superseded {
                    continue;
                }
                // Determine insertion point before any movement. Retain only
                // the smallest P actual visible keys, recording omitted live
                // members to prove whether the private range is exhausted.
                let mut low = 0;
                let mut high = rows.as_slice().len();
                while low < high {
                    current(g)?;
                    g.consume_work(1)?;
                    let mid = low + (high - low) / 2;
                    match compare_retained_durable_keys(
                        &kd,
                        &entry.key,
                        rows.as_slice()[mid].key(),
                        g,
                    )? {
                        Ordering::Less => high = mid,
                        Ordering::Equal => return Err(crate::invalid()),
                        Ordering::Greater => low = mid + 1,
                    }
                }
                let insertion = low;
                let len = rows.as_slice().len();
                if len == page {
                    has_more = true;
                    if insertion == page {
                        continue;
                    }
                    let moves = u64::try_from(len - insertion).map_err(|_| crate::exhausted())?;
                    g.consume_work(moves)?;
                    current(g)?;
                    rows.as_mut_slice()[page - 1] = DurableHistoricalRow(entry);
                    rows.as_mut_slice()[insertion..].rotate_right(1);
                } else {
                    let moves = u64::try_from(len - insertion).map_err(|_| crate::exhausted())?;
                    g.consume_work(moves)?;
                    current(g)?;
                    rows.try_push_owned(DurableHistoricalRow(entry))
                        .map_err(|_| crate::exhausted())?;
                    rows.as_mut_slice()[insertion..].rotate_right(1);
                }
            }
            current(g)
        })();
        if let Err(e) = result {
            rows.release_checked()?;
            return Err(e);
        }
        Ok(DurablePrivateRange { rows, has_more })
    }

    /// Current open owner and checked capacity before any candidate copying.
    fn preflight_batch(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        expected_frontier: u64,
        count: usize,
        g: &RequestGrant<'a>,
    ) -> Result<u64> {
        use samueldb_core::context::DurablePhase;
        self.validate_private(attempt, g)?;
        if !matches!(attempt.phase(), DurablePhase::Stage | DurablePhase::Write)
            || attempt.original().is_none_or(|o| o.kind() != "d1c.write")
            || expected_frontier != self.frontier
        {
            return Err(crate::denied());
        }
        if count == 0 {
            return Err(crate::invalid());
        }
        let total = self
            .rows
            .as_slice()
            .len()
            .checked_add(count)
            .ok_or_else(crate::exhausted)?;
        if total > self.rows.capacity() {
            return Err(crate::exhausted());
        }
        self.frontier.checked_add(1).ok_or_else(crate::exhausted)
    }

    /// One exact final effect retained for the existing private append API.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare<'s, 'p>(
        &'s mut self,
        attempt: &'s samueldb_core::context::DurableAttempt<'p, 'a>,
        expected_frontier: u64,
        id: [u8; 16],
        key: &Value<'a>,
        expected_old: Option<u64>,
        input: Option<DurableRowInput<'_, 'a>>,
        g: &mut RequestGrant<'a>,
    ) -> Result<DurableRowAppend<'s, 'h, 'p, 'a>> {
        let position = self.preflight_batch(attempt, expected_frontier, 1, g)?;
        let entry = self.prepare_version(attempt, position, id, key, expected_old, input, g)?;
        Ok(DurableRowAppend {
            root: self,
            attempt,
            entry,
        })
    }

    /// All-effects preflight against the same original base cut. Caller
    /// provides already selected final effects; duplicates and identical
    /// replacements refuse rather than silently altering the frozen request.
    pub fn prepare_batch<'s, 'p>(
        &'s mut self,
        attempt: &'s samueldb_core::context::DurableAttempt<'p, 'a>,
        expected_frontier: u64,
        mutations: &[DurableRowMutation<'_, 'a>],
        g: &mut RequestGrant<'a>,
    ) -> Result<DurableRowBatchAppend<'s, 'h, 'p, 'a>> {
        let position = self.preflight_batch(attempt, expected_frontier, mutations.len(), g)?;
        let mut entries =
            g.try_retained_vector(u64::try_from(mutations.len()).map_err(|_| crate::exhausted())?)?;
        let checked = (|| -> Result<()> {
            for (index, m) in mutations.iter().enumerate() {
                attempt.validate_current()?;
                g.consume_work(1)?;
                let object = self
                    .catalog
                    .candidate_at(attempt, self.base, m.object, g)?
                    .ok_or_else(crate::denied)?;
                let desc = samueldb_types::DurableTypeDescriptor::bind(
                    attempt,
                    Self::key_domain(object.shape(), g, None)?,
                    samueldb_types::TypeRole::Key,
                )?;
                for old in &mutations[..index] {
                    g.consume_work(1)?;
                    if old.object == m.object
                        && samueldb_types::compare_durable_keys(&desc, old.key, m.key, g)?
                            == Ordering::Equal
                    {
                        return Err(crate::invalid());
                    }
                }
                let entry = self.prepare_version(
                    attempt,
                    position,
                    m.object,
                    m.key,
                    m.expected_old,
                    m.input,
                    g,
                )?;
                if let Err(entry) = entries.try_push_owned(entry) {
                    entry.release_checked()?;
                    return Err(crate::exhausted());
                }
            }
            self.validate_private(attempt, g)
        })();
        if let Err(e) = checked {
            release_private_versions(entries)?;
            return Err(e);
        }
        Ok(DurableRowBatchAppend {
            root: self,
            attempt,
            entries,
            position,
        })
    }
    /// Exact private fixed Catalog inventory; not an independently published descriptor.
    pub fn catalog(&self) -> &samueldb_catalog::DurableCatalogCandidate<'h, 'a> {
        &self.catalog
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_version(
        &self,
        attempt: &samueldb_core::context::DurableAttempt<'_, 'a>,
        position: u64,
        id: [u8; 16],
        key: &Value<'a>,
        expected_old: Option<u64>,
        input: Option<DurableRowInput<'_, 'a>>,
        g: &mut RequestGrant<'a>,
    ) -> Result<DurablePrivateVersion<'a>> {
        use samueldb_catalog::DurablePreparedShape;
        use samueldb_types::{
            compare_durable_keys, validate_durable_key, validate_durable_value,
            DurableTypeDescriptor, TypeRole,
        };
        let object = self
            .catalog
            .candidate_at(attempt, self.base, id, g)?
            .ok_or_else(crate::denied)?;
        object.validate_private(attempt, g)?;
        if object.candidate_position() >= position {
            return Err(crate::denied());
        }
        let key_descriptor = DurableTypeDescriptor::bind(
            attempt,
            Self::key_domain(object.shape(), g, None)?,
            TypeRole::Key,
        )?;
        validate_durable_key(&key_descriptor, key, g)?;
        let visible = self
            .lookup_version(&key_descriptor, self.frontier, id, key, g, None)?
            .filter(|v| v.row.is_some());
        let visible_position = visible.map(|v| v.position);
        if visible_position != expected_old || (input.is_none() && visible_position.is_none()) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Serialization,
                samueldb_error::OperationPhase::Validation,
            ));
        }
        // Complete domain and primary-key validation precedes all owning copies.
        let row = match (object.shape(), input) {
            (_, None) => None,
            (DurablePreparedShape::Kv { value, .. }, Some(DurableRowInput::Kv(v))) => {
                let desc = DurableTypeDescriptor::bind(attempt, *value, TypeRole::KvValue)?;
                validate_durable_value(&desc, v, g)?;
                if let Some(old) = visible {
                    let Some(DurablePrivateRow::Kv(previous)) = &old.row else {
                        return Err(crate::invalid());
                    };
                    if samueldb_types::equal_retained_durable_value(&desc, previous, v, g)? {
                        return Err(crate::invalid());
                    }
                }
                Some(DurablePrivateRow::Kv(v.copy_charged(g)?))
            }
            (DurablePreparedShape::Relation(fields), Some(DurableRowInput::Relation(values))) => {
                if fields.as_slice().len() != values.len() {
                    return Err(crate::invalid());
                }
                let previous = match visible.map(|v| v.row.as_ref()) {
                    None => None,
                    Some(Some(DurablePrivateRow::Relation(cells)))
                        if cells.as_slice().len() == values.len() =>
                    {
                        Some(cells.as_slice())
                    }
                    _ => return Err(crate::invalid()),
                };
                let mut unchanged = previous.is_some();
                for (index, (f, v)) in fields.as_slice().iter().zip(values).enumerate() {
                    attempt.validate_current()?;
                    g.consume_work(1)?;
                    let spec = f.spec();
                    let desc = DurableTypeDescriptor::bind(
                        attempt,
                        spec.declared(),
                        TypeRole::Field {
                            nullable: spec.nullable(),
                        },
                    )?;
                    validate_durable_value(&desc, v, g)?;
                    if let Some(previous) = previous {
                        let equal = samueldb_types::equal_retained_durable_value(
                            &desc,
                            &previous[index],
                            v,
                            g,
                        )?;
                        unchanged &= equal;
                    }
                    if spec.primary()
                        && compare_durable_keys(&key_descriptor, key, v, g)? != Ordering::Equal
                    {
                        return Err(crate::invalid());
                    }
                }
                if unchanged {
                    return Err(crate::invalid());
                }
                let mut retained = g.try_retained_vector(
                    u64::try_from(values.len()).map_err(|_| crate::exhausted())?,
                )?;
                for v in values {
                    let owned = match v.copy_charged(g) {
                        Ok(owned) => owned,
                        Err(e) => {
                            DurablePrivateRow::Relation(retained).release_checked()?;
                            return Err(e);
                        }
                    };
                    if let Err(owned) = retained.try_push_owned(owned) {
                        // Drain every initialized retained cell, including when
                        // settlement of the refused incoming cell fails.
                        owned
                            .release_checked()
                            .and(DurablePrivateRow::Relation(retained).release_checked())?;
                        return Err(crate::exhausted());
                    }
                }
                Some(DurablePrivateRow::Relation(retained))
            }
            _ => return Err(crate::invalid()),
        };
        let key = match key.copy_charged(g) {
            Ok(key) => key,
            Err(e) => {
                if let Some(row) = row {
                    row.release_checked()?;
                }
                return Err(e);
            }
        };
        let entry = DurablePrivateVersion {
            object: id,
            key,
            row,
            position,
            old: visible_position,
        };
        if let Err(e) = self.validate_private(attempt, g) {
            entry.release_checked()?;
            return Err(e);
        }
        Ok(entry)
    }
    /// Preserve this exact pending private root after unknown owner custody.
    pub fn retain_unresolved(&mut self) {
        self.unresolved = true;
        self.catalog.retain_unresolved();
        for entry in self.rows.as_mut_slice() {
            entry.retain_unresolved();
        }
        self.rows.retain_unresolved();
    }
    /// Release exact detached private history after independent owner drain.
    pub fn release_checked(mut self) -> Result<()> {
        let mut status = Ok(());
        while let Some(entry) = self.rows.swap_remove_owned(0) {
            let observed = entry.release_checked();
            if status.is_ok() {
                status = observed;
            }
        }
        status
            .and(self.rows.release_checked())
            .and(self.catalog.release_checked())
    }
}

/// Neutral projection from the independently checked current Transaction
/// replay and StorageAPI decoder; this projection cannot authenticate bytes.
#[cfg(feature = "private-staging-row-recovery-fixture")]
#[derive(Clone, Copy)]
pub struct RecoveredPrivateFieldInput<'v, 'a> {
    pub id: [u8; 16],
    pub value: &'v Value<'a>,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
#[derive(Clone, Copy)]
pub enum RecoveredPrivateRowValue<'v, 'a> {
    Kv(&'v Value<'a>),
    Relation(&'v [RecoveredPrivateFieldInput<'v, 'a>]),
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
#[derive(Clone, Copy)]
pub struct RecoveredPrivateRowInput<'v, 'a> {
    pub object: [u8; 16],
    pub position: u64,
    pub old_position: Option<u64>,
    pub canonical_key: &'v [u8],
    pub canonical_row: &'v [u8],
    pub key: &'v Value<'a>,
    pub value: RecoveredPrivateRowValue<'v, 'a>,
}

/// Actual selected recovered Model history member. Retains the canonical
/// owner projection and owning typed values; never a public row or receipt.
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct RecoveredPrivateModelRow<'a> {
    version: DurablePrivateVersion<'a>,
    canonical_key: CheckedBytes<'a>,
    canonical_row: CheckedBytes<'a>,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'a> RecoveredPrivateModelRow<'a> {
    pub fn object(&self) -> [u8; 16] {
        self.version.object
    }
    pub fn position(&self) -> u64 {
        self.version.position
    }
    pub fn key(&self) -> &Value<'a> {
        &self.version.key
    }
    pub fn row(&self) -> Option<&DurablePrivateRow<'a>> {
        self.version.row.as_ref()
    }
    pub fn canonical_key(&self) -> &[u8] {
        self.canonical_key.as_bytes()
    }
    pub fn canonical_row(&self) -> &[u8] {
        self.canonical_row.as_bytes()
    }
    fn retain_unresolved(&mut self) {
        self.version.retain_unresolved();
        self.canonical_key.retain_unresolved();
        self.canonical_row.retain_unresolved();
    }
    fn release_checked(self) -> Result<()> {
        self.version
            .release_checked()
            .and(self.canonical_key.release_checked())
            .and(self.canonical_row.release_checked())
    }
}

/// A new private immutable history root from the actual selected complete
/// fixed Catalog plus first committed insert-only row batch. There is no
/// rowless constructor, ordinary DurableAttempt or serving interface. The
/// trusted static Transaction owner MUST independently decode the exact
/// native post-image and supply the complete roster, in original operation
/// order; the Model cannot authenticate neutral canonical projections.
///
/// ```compile_fail
/// fn forge<'h,'a>() -> samueldb_model::RecoveredPrivateModel<'h,'a> {
///     samueldb_model::RecoveredPrivateModel {
///         catalog: None, rows: None, terminal: todo!(), coordinates: (0,0,0), unresolved: false
///     }
/// }
/// ```
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct RecoveredPrivateModel<'h, 'a> {
    catalog: Option<samueldb_catalog::RecoveredPrivateCatalog<'h, 'a>>,
    rows: Option<ChargedBuffer<'a, Vec<RecoveredPrivateModelRow<'a>>>>,
    terminal: samueldb_core::PrivateDispatchCommitCoordinates,
    coordinates: (u64, u64, u128),
    unresolved: bool,
}

#[cfg(feature = "private-staging-row-recovery-fixture")]
fn recovered_cancel(c: &core::sync::atomic::AtomicBool) -> Result<()> {
    DurableModelHistory::check_cancel(Some(c))
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
fn check_recovered_scalar<'a>(
    value: &Value<'a>,
    declared: DeclaredType,
    nullable: bool,
    permit: &samueldb_core::PrivatePostStagePermit<'_, 'a>,
    g: &mut RequestGrant<'a>,
) -> Result<()> {
    g.consume_work(1)?;
    if !value.matches_attempt(permit.lineage())
        || !value.same_ledger(g)
        || match value.declared_type() {
            None => !nullable,
            Some(t) => t != declared,
        }
    {
        return Err(crate::invalid());
    }
    Ok(())
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
fn recovered_key_cmp<'a>(
    a: &Value<'a>,
    b: &Value<'a>,
    g: &mut RequestGrant<'a>,
) -> Result<Ordering> {
    g.consume_work(1)?;
    match (a, b) {
        (Value::Integer(a), Value::Integer(b)) => samueldb_numeric::integer_cmp(a, b, g),
        (Value::Text(a), Value::Text(b)) => recovered_bytes_cmp(a.as_bytes(), b.as_bytes(), g),
        (Value::Bytes(a), Value::Bytes(b)) => recovered_bytes_cmp(a.as_bytes(), b.as_bytes(), g),
        _ => Err(crate::invalid()),
    }
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
fn recovered_bytes_cmp(a: &[u8], b: &[u8], g: &mut RequestGrant<'_>) -> Result<Ordering> {
    g.consume_work(u64::try_from(a.len().min(b.len())).map_err(|_| crate::exhausted())?)?;
    Ok(a.cmp(b))
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
fn recovered_row_compare<'a>(
    a: &RecoveredPrivateRowInput<'_, 'a>,
    b: &RecoveredPrivateRowInput<'_, 'a>,
    canonical: bool,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<Ordering> {
    recovered_cancel(c)?;
    g.consume_work(16)?;
    let object = a.object.cmp(&b.object);
    if object != Ordering::Equal {
        return Ok(object);
    }
    if canonical {
        recovered_bytes_cmp(a.canonical_key, b.canonical_key, g)
    } else {
        recovered_key_cmp(a.key, b.key, g)
    }
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
fn recovered_sift<'v, 'a>(
    rows: &mut [&'v RecoveredPrivateRowInput<'v, 'a>],
    mut root: usize,
    end: usize,
    canonical: bool,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    while root < end / 2 {
        let left = root
            .checked_mul(2)
            .and_then(|v| v.checked_add(1))
            .ok_or_else(crate::exhausted)?;
        let right = left.checked_add(1).ok_or_else(crate::exhausted)?;
        let greatest = if right < end
            && recovered_row_compare(rows[left], rows[right], canonical, g, c)? == Ordering::Less
        {
            right
        } else {
            left
        };
        if recovered_row_compare(rows[root], rows[greatest], canonical, g, c)? != Ordering::Less {
            break;
        }
        g.consume_work(1)?;
        rows.swap(root, greatest);
        root = greatest;
    }
    Ok(())
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
fn validate_distinct_recovered_rows<'v, 'a>(
    input: &'v [RecoveredPrivateRowInput<'v, 'a>],
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    let mut rows =
        g.try_retained_vector(u64::try_from(input.len()).map_err(|_| crate::exhausted())?)?;
    let result = (|| {
        for row in input {
            recovered_cancel(c)?;
            g.consume_work(1)?;
            rows.try_push(row)?;
        }
        let rows = rows.as_mut_slice();
        let n = rows.len();
        // Preserve exact owner operation order; sort only ephemeral borrowed
        // indices, once by canonical identity and once by exact typed keys.
        for canonical in [true, false] {
            for root in (0..n / 2).rev() {
                recovered_sift(rows, root, n, canonical, g, c)?;
            }
            for end in (1..n).rev() {
                g.consume_work(1)?;
                rows.swap(0, end);
                recovered_sift(rows, 0, end, canonical, g, c)?;
            }
            for adjacent in rows.windows(2) {
                if recovered_row_compare(adjacent[0], adjacent[1], canonical, g, c)?
                    == Ordering::Equal
                {
                    return Err(crate::invalid());
                }
            }
        }
        recovered_cancel(c)
    })();
    rows.release_checked()?;
    result
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
fn release_recovered_rows(
    mut rows: ChargedBuffer<'_, Vec<RecoveredPrivateModelRow<'_>>>,
) -> Result<()> {
    let mut status = Ok(());
    while let Some(row) = rows.swap_remove_owned(0) {
        status = status.and(row.release_checked());
    }
    status.and(rows.release_checked())
}

#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'h, 'a> RecoveredPrivateModel<'h, 'a> {
    /// Allocate and validate the complete actual selected row terminal in a
    /// private preparation envelope. The successful ownership move is the
    /// only logical installation boundary; errors return exact still-held
    /// recovered Catalog and never infer abort of the committed native effect.
    #[allow(clippy::result_large_err)]
    pub fn adopt_private(
        catalog: samueldb_catalog::RecoveredPrivateCatalog<'h, 'a>,
        permit: &samueldb_core::PrivatePostStagePermit<'_, 'a>,
        input: &[RecoveredPrivateRowInput<'_, 'a>],
        g: &mut RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> core::result::Result<
        Self,
        (
            samueldb_error::G1vError,
            samueldb_catalog::RecoveredPrivateCatalog<'h, 'a>,
        ),
    > {
        let terminal = permit.terminal();
        let coords = catalog.coordinates();
        let validated = (|| {
            recovered_cancel(c)?;
            catalog.validate_private(permit, g)?;
            if permit.phase() != samueldb_core::PrivatePostStagePhase::Recovery
                || coords.0 != terminal.position
                || terminal.effect_count == 0
                || u64::try_from(input.len()).map_err(|_| crate::exhausted())?
                    != terminal.effect_count
                || permit.prior_terminal().position.checked_add(1) != Some(terminal.position)
            {
                return Err(crate::denied());
            }
            // Every row is part of exactly this post-create insert-only stage.
            // Static replay already authenticates the full canonical operation
            // roster, but independently reject structurally conflicting input.
            for row in input {
                recovered_cancel(c)?;
                permit.validate_current()?;
                g.consume_work(1)?;
                if row.position != terminal.position
                    || row.old_position.is_some()
                    || row.canonical_key.is_empty()
                    || row.canonical_row.is_empty()
                {
                    return Err(crate::invalid());
                }
                // Recovered fixed Catalog guarantees contiguous checked
                // object allocation identity and creation ordering.
                let slot = u128::from_be_bytes(row.object)
                    .checked_sub(2)
                    .ok_or_else(crate::denied)?;
                let slot = usize::try_from(slot).map_err(|_| crate::denied())?;
                g.consume_work(1)?;
                let descriptor = catalog
                    .entries()
                    .get(slot)
                    .filter(|d| d.object() == row.object)
                    .ok_or_else(crate::denied)?;
                if descriptor.position() >= row.position || descriptor.epoch() > coords.1 {
                    return Err(crate::invalid());
                }
                use samueldb_catalog::DurablePreparedShape;
                match (descriptor.shape(), &row.value) {
                    (DurablePreparedShape::Kv { key, value }, RecoveredPrivateRowValue::Kv(v)) => {
                        if !key.supports_key() {
                            return Err(crate::invalid());
                        }
                        check_recovered_scalar(row.key, *key, false, permit, g)?;
                        check_recovered_scalar(v, *value, false, permit, g)?;
                    }
                    (
                        DurablePreparedShape::Relation(fields),
                        RecoveredPrivateRowValue::Relation(values),
                    ) => {
                        if fields.as_slice().len() != values.len() {
                            return Err(crate::invalid());
                        }
                        let mut primary = false;
                        for (field, value) in fields.as_slice().iter().zip(*values) {
                            recovered_cancel(c)?;
                            let spec = field.spec();
                            if spec.field_id() != value.id {
                                return Err(crate::invalid());
                            }
                            check_recovered_scalar(
                                value.value,
                                spec.declared(),
                                spec.nullable(),
                                permit,
                                g,
                            )?;
                            if spec.primary() {
                                if primary || !spec.declared().supports_key() {
                                    return Err(crate::invalid());
                                }
                                primary = true;
                                check_recovered_scalar(row.key, spec.declared(), false, permit, g)?;
                                if recovered_key_cmp(row.key, value.value, g)? != Ordering::Equal {
                                    return Err(crate::invalid());
                                }
                            }
                        }
                        if !primary {
                            return Err(crate::invalid());
                        }
                    }
                    _ => return Err(crate::invalid()),
                }
            }
            validate_distinct_recovered_rows(input, g, c)?;
            permit.validate_current()?;
            recovered_cancel(c)
        })();
        if let Err(e) = validated {
            return Err((e, catalog));
        }
        let mut rows = match g.try_retained_vector(terminal.effect_count) {
            Ok(rows) => rows,
            Err(e) => return Err((e, catalog)),
        };
        let prepared = (|| {
            for row in input {
                recovered_cancel(c)?;
                permit.validate_current()?;
                let owned = Self::copy_recovered_row(row, g, c)?;
                if let Err(owned) = rows.try_push_owned(owned) {
                    owned.release_checked()?;
                    return Err(crate::exhausted());
                }
            }
            catalog.validate_private(permit, g)?;
            recovered_cancel(c)?;
            permit.validate_current()
        })();
        if let Err(e) = prepared {
            let status = release_recovered_rows(rows);
            return Err((status.err().unwrap_or(e), catalog));
        }
        Ok(Self {
            catalog: Some(catalog),
            rows: Some(rows),
            terminal,
            coordinates: coords,
            unresolved: false,
        })
    }
    fn copy_recovered_row(
        input: &RecoveredPrivateRowInput<'_, 'a>,
        g: &mut RequestGrant<'a>,
        c: &core::sync::atomic::AtomicBool,
    ) -> Result<RecoveredPrivateModelRow<'a>> {
        let row = match &input.value {
            RecoveredPrivateRowValue::Kv(v) => DurablePrivateRow::Kv(v.copy_charged(g)?),
            RecoveredPrivateRowValue::Relation(values) => {
                let mut cells = g.try_retained_vector(
                    u64::try_from(values.len()).map_err(|_| crate::exhausted())?,
                )?;
                let checked = (|| {
                    for v in *values {
                        recovered_cancel(c)?;
                        let owned = v.value.copy_charged(g)?;
                        if let Err(owned) = cells.try_push_owned(owned) {
                            owned.release_checked()?;
                            return Err(crate::exhausted());
                        }
                    }
                    Ok(())
                })();
                if let Err(e) = checked {
                    DurablePrivateRow::Relation(cells).release_checked()?;
                    return Err(e);
                }
                DurablePrivateRow::Relation(cells)
            }
        };
        let key = match input.key.copy_charged(g) {
            Ok(v) => v,
            Err(e) => {
                row.release_checked()?;
                return Err(e);
            }
        };
        let version = DurablePrivateVersion {
            object: input.object,
            position: input.position,
            old: None,
            key,
            row: Some(row),
        };
        let canonical_key = match CheckedBytes::from_bytes(input.canonical_key, g) {
            Ok(v) => v,
            Err(e) => {
                version.release_checked()?;
                return Err(e);
            }
        };
        let canonical_row = match CheckedBytes::from_bytes(input.canonical_row, g) {
            Ok(v) => v,
            Err(e) => {
                version
                    .release_checked()
                    .and(canonical_key.release_checked())?;
                return Err(e);
            }
        };
        Ok(RecoveredPrivateModelRow {
            version,
            canonical_key,
            canonical_row,
        })
    }
    pub fn coordinates(&self) -> (u64, u64, u128) {
        self.coordinates
    }
    /// Private static owner inspection only under the exact current permit.
    pub fn validate_private(
        &self,
        permit: &samueldb_core::PrivatePostStagePermit<'_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        if self.unresolved || self.terminal != permit.terminal() || !permit.same_ledger(g) {
            return Err(crate::denied());
        }
        let catalog = self.catalog.as_ref().ok_or_else(crate::denied)?;
        let rows = self.rows.as_ref().ok_or_else(crate::denied)?;
        if !rows.same_ledger(g) || self.coordinates != catalog.coordinates() {
            return Err(crate::denied());
        }
        catalog.validate_private(permit, g)?;
        permit.validate_current()
    }
    pub fn rows<'v>(
        &'v self,
        permit: &'v samueldb_core::PrivatePostStagePermit<'_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<&'v [RecoveredPrivateModelRow<'a>]> {
        self.validate_private(permit, g)?;
        Ok(self.rows.as_ref().ok_or_else(crate::denied)?.as_slice())
    }
    pub fn catalog<'v>(
        &'v self,
        permit: &'v samueldb_core::PrivatePostStagePermit<'_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<&'v samueldb_catalog::RecoveredPrivateCatalog<'h, 'a>> {
        self.validate_private(permit, g)?;
        self.catalog.as_ref().ok_or_else(crate::denied)
    }
    /// Exact private owner retirement only. Refusal retains the complete
    /// original state; checked disposal cannot imply the native writer drained.
    pub fn retire_private(
        mut self,
        permit: &samueldb_core::PrivatePostStagePermit<'_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        if permit.phase() != samueldb_core::PrivatePostStagePhase::Retirement {
            return Err(crate::denied());
        }
        self.validate_private(permit, g)?;
        let rows = self.rows.take().ok_or_else(crate::denied)?;
        let catalog = self.catalog.take().ok_or_else(crate::denied)?;
        release_recovered_rows(rows).and(catalog.release_checked())
    }
    pub fn retain_unresolved(&mut self) {
        self.unresolved = true;
        if let Some(rows) = self.rows.as_mut() {
            for row in rows.as_mut_slice() {
                row.retain_unresolved();
            }
            rows.retain_unresolved();
        }
        if let Some(catalog) = self.catalog.as_mut() {
            catalog.retain_unresolved();
        }
    }
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl Drop for RecoveredPrivateModel<'_, '_> {
    fn drop(&mut self) {
        if self.rows.is_some() || self.catalog.is_some() {
            self.retain_unresolved();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visibility_never_conflates_staged_and_committed() {
        let r = ReadCut::Reader { frontier: 2 };
        assert!(r.validate(Visibility::Committed(2)).is_ok());
        assert!(r.validate(Visibility::Committed(0)).is_err());
        assert!(r.validate(Visibility::Committed(3)).is_err());
        assert!(r.validate(Visibility::Staged).is_err());
        let w = ReadCut::Writer {
            base_frontier: 2,
            overlay_generation: 1,
        };
        assert!(w.validate(Visibility::Staged).is_ok());
        assert!(w.validate(Visibility::Committed(3)).is_err());
        assert!(StagedEffect::from_owner_observation(1, 0).is_err());
    }
}
