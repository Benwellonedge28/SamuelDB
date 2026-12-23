//! Safe synchronous private filesystem mechanics fixtures.
//! No storage provider or power-loss durability qualification is issued.
use crate::ByteBuffer;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{AttemptLineage, ChargedBuffer, RequestGrant};
use std::{
    fs::{self, DirBuilder, File, Metadata, OpenOptions, TryLockError},
    io::{ErrorKind, Read, Seek, SeekFrom, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{DirBuilderExt, FileExt, MetadataExt, OpenOptionsExt},
    },
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

fn err(code: ErrorCode, phase: OperationPhase) -> G1vError {
    G1vError::refusal(code, phase)
}
fn denied() -> G1vError {
    err(ErrorCode::Denied, OperationPhase::Scope)
}
fn invalid() -> G1vError {
    err(ErrorCode::InvalidValue, OperationPhase::Validation)
}
fn unresolved() -> G1vError {
    G1vError::unavailable_fence(OperationPhase::Publication)
}
fn overflow() -> G1vError {
    G1vError::checked_bound_overflow(OperationPhase::Admission)
}
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| overflow())
}
fn io(e: std::io::Error) -> G1vError {
    match e.kind() {
        ErrorKind::PermissionDenied => denied(),
        ErrorKind::Unsupported => err(ErrorCode::Unsupported, OperationPhase::Admission),
        ErrorKind::AlreadyExists => err(ErrorCode::DuplicateIdentity, OperationPhase::Validation),
        _ => unresolved(),
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FileId {
    dev: u64,
    ino: u64,
}
impl FileId {
    fn from(m: &Metadata) -> Self {
        Self {
            dev: m.dev(),
            ino: m.ino(),
        }
    }
}
/// Explicit trusted fixture-owner assertions only. They are not proof of safe
/// confinement and never grant production durable capability. The caller
/// independently excludes hostile/mutable parents, mount changes, aliases and
/// non-participating writers for the complete fixture lifetime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixtureScope {
    pub provider: [u8; 16],
    pub qualification_generation: u64,
    pub closed_private_parent: bool,
    pub all_writers_cooperative: bool,
    pub stable_mount: bool,
}
impl FixtureScope {
    fn validate(self) -> Result<()> {
        if self.provider == [0; 16]
            || self.qualification_generation == 0
            || !self.closed_private_parent
            || !self.all_writers_cooperative
            || !self.stable_mount
        {
            return Err(denied());
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parent {
    Root,
    Manifests,
    Data,
    Wal,
}
impl Parent {
    const fn dir(self) -> Option<&'static str> {
        match self {
            Self::Root => None,
            Self::Manifests => Some("manifests"),
            Self::Data => Some("data"),
            Self::Wal => Some("wal"),
        }
    }
    const fn index(self) -> usize {
        match self {
            Self::Root => 0,
            Self::Manifests => 1,
            Self::Data => 2,
            Self::Wal => 3,
        }
    }
}
/// Names never contain a separator, dot component, alternate case of the lock,
/// root descriptor, or CURRENT slot. This is a private fixture namespace, not
/// the durable wire name registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Name<'n> {
    parent: Parent,
    text: &'n str,
}
impl<'n> Name<'n> {
    pub fn immutable(parent: Parent, text: &'n str) -> Result<Self> {
        if text.is_empty()
            || !text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || text == "lock"
            || text == "manifests"
            || text == "data"
            || text == "wal"
        {
            return Err(invalid());
        }
        Ok(Self { parent, text })
    }
    pub const fn store_meta() -> Name<'static> {
        Name {
            parent: Parent::Root,
            text: "Store.meta",
        }
    }
    pub const fn parent(self) -> Parent {
        self.parent
    }
    pub const fn as_str(self) -> &'n str {
        self.text
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    A,
    B,
}
impl Slot {
    const fn name(self) -> Name<'static> {
        Name {
            parent: Parent::Root,
            text: match self {
                Self::A => "CURRENT.A",
                Self::B => "CURRENT.B",
            },
        }
    }
}
fn check_dir(p: &Path, expected: FileId) -> Result<File> {
    let m = fs::symlink_metadata(p).map_err(io)?;
    if !m.file_type().is_dir() || FileId::from(&m) != expected {
        return Err(denied());
    }
    let f = File::open(p).map_err(io)?;
    if FileId::from(&f.metadata().map_err(io)?) != expected {
        return Err(denied());
    }
    Ok(f)
}
fn checked_file(p: &Path, write: bool) -> Result<(File, FileId)> {
    let m = fs::symlink_metadata(p).map_err(io)?;
    if !m.file_type().is_file() || m.nlink() != 1 {
        return Err(denied());
    }
    let f = OpenOptions::new()
        .read(true)
        .write(write)
        .open(p)
        .map_err(io)?;
    let id = FileId::from(&m);
    let observed = f.metadata().map_err(io)?;
    if FileId::from(&observed) != id || observed.nlink() != 1 {
        return Err(denied());
    }
    Ok((f, id))
}
fn prove_absent(p: &Path) -> Result<()> {
    match fs::symlink_metadata(p) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Ok(_) => Err(err(
            ErrorCode::DuplicateIdentity,
            OperationPhase::Validation,
        )),
        Err(e) => Err(io(e)),
    }
}
fn exclusive(p: &Path) -> Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(p)
        .map_err(io)
}
// Account exactly measured path backing under the Resource owner. All path
// joins are checked before allocation; operation closure cannot retain path.
fn path_call<'a, T>(
    root: &Path,
    parent: Parent,
    name: Option<&str>,
    g: &mut RequestGrant<'a>,
    f: impl FnOnce(&Path, &mut RequestGrant<'a>) -> Result<T>,
) -> Result<T> {
    let raw = root.as_os_str().as_bytes();
    let mut len = raw.len();
    for component in [parent.dir(), name].into_iter().flatten() {
        len = len
            .checked_add(component.len())
            .and_then(|v| v.checked_add(1))
            .ok_or_else(overflow)?;
    }
    let capacity = units(len)?;
    g.consume_work(capacity)?;
    let mut bytes = g.try_retained_vector(capacity)?;
    let initialized = (|| {
        for &b in raw {
            bytes.try_push(b)?
        }
        for component in [parent.dir(), name].into_iter().flatten() {
            bytes.try_push(b'/')?;
            for &b in component.as_bytes() {
                bytes.try_push(b)?
            }
        }
        Ok(())
    })();
    if let Err(e) = initialized {
        bytes.release_checked()?;
        return Err(e);
    }
    let p = Path::new(std::ffi::OsStr::from_bytes(bytes.as_slice()));
    let result = f(p, g);
    bytes.release_checked()?;
    result
}
/// Root cannot bind to existing user data: provision creates a fresh directory
/// and exclusive anchor. Failed provision leaves the exact unfinished fixture
/// for caller inspection; no implicit removal or adoption.
pub struct FixtureRoot<'p> {
    path: &'p Path,
    scope: FixtureScope,
    parents: [FileId; 4],
    anchor: FileId,
    last_fence: u64,
    poisoned: bool,
}
impl<'p> FixtureRoot<'p> {
    pub fn provision(
        path: &'p Path,
        scope: FixtureScope,
        g: &mut RequestGrant<'_>,
    ) -> Result<Self> {
        scope.validate()?;
        if !path.is_absolute()
            || path.components().any(|c| {
                matches!(
                    c,
                    std::path::Component::ParentDir | std::path::Component::CurDir
                )
            })
        {
            return Err(denied());
        }
        let parent = path.parent().ok_or_else(denied)?;
        let metadata = fs::symlink_metadata(parent).map_err(io)?;
        if !metadata.file_type().is_dir() {
            return Err(denied());
        }
        g.consume_work(units(path.as_os_str().as_bytes().len())?)?;
        let mut d = DirBuilder::new();
        d.mode(0o700);
        d.create(path).map_err(io)?;
        let root_id = FileId::from(&fs::symlink_metadata(path).map_err(io)?);
        let mut parents = [root_id; 4];
        let anchor = path_call(path, Parent::Root, Some("lock"), g, |p, _| {
            let f = exclusive(p)?;
            f.sync_all().map_err(io)?;
            Ok(FileId::from(&f.metadata().map_err(io)?))
        })?;
        // Before other fresh namespace work, take the existing stable lock anchor.
        let anchor_file = path_call(path, Parent::Root, Some("lock"), g, |p, _| {
            let (f, id) = checked_file(p, true)?;
            if id != anchor {
                return Err(denied());
            }
            lock(&f)?;
            Ok(f)
        })?;
        for role in [Parent::Manifests, Parent::Data, Parent::Wal] {
            parents[role.index()] = path_call(path, role, None, g, |p, _| {
                let mut d = DirBuilder::new();
                d.mode(0o700);
                d.create(p).map_err(io)?;
                let id = FileId::from(&fs::symlink_metadata(p).map_err(io)?);
                check_dir(p, id)?.sync_all().map_err(io)?;
                Ok(id)
            })?;
        }
        check_dir(path, root_id)?.sync_all().map_err(io)?;
        check_dir(parent, FileId::from(&metadata))?
            .sync_all()
            .map_err(io)?;
        drop(anchor_file);
        Ok(Self {
            path,
            scope,
            parents,
            anchor,
            last_fence: 0,
            poisoned: false,
        })
    }
    pub fn acquire<'r>(&'r mut self, g: &mut RequestGrant<'_>) -> Result<Fence<'r, 'p>> {
        if self.poisoned {
            return Err(unresolved());
        }
        let generation = self.last_fence.checked_add(1).ok_or_else(overflow)?;
        let file = path_call(self.path, Parent::Root, Some("lock"), g, |p, _| {
            let (f, id) = checked_file(p, true)?;
            if id != self.anchor {
                return Err(denied());
            }
            lock(&f)?;
            Ok(f)
        })?;
        check_dir(self.path, self.parents[0])?;
        self.last_fence = generation;
        Ok(Fence {
            root: self,
            anchor: file,
            generation,
            sequence: 0,
            pending: None,
            pending_append: None,
        })
    }
}
/// Selected process verification only. The parent is exclusively created by
/// this constructor, never bound to an arbitrary pre-existing database path.
/// The only capturable child is its fixed private "store" fixture directory.
#[cfg(feature = "d1c-process-crash-verify")]
pub struct DisposableReadParent<'p> {
    path: &'p Path,
    directory: File,
    id: FileId,
    uid: u32,
    scope: FixtureScope,
}
#[cfg(feature = "d1c-process-crash-verify")]
fn private_dir(
    path: &Path,
    expected: Option<FileId>,
    uid: u32,
    dev: u64,
) -> Result<(File, FileId)> {
    let m = fs::symlink_metadata(path).map_err(io)?;
    let id = FileId::from(&m);
    if !m.file_type().is_dir()
        || m.uid() != uid
        || id.dev != dev
        || m.mode() & 0o777 != 0o700
        || expected.is_some_and(|old| old != id)
    {
        return Err(denied());
    }
    let file = check_dir(path, id)?;
    let actual = file.metadata().map_err(io)?;
    if actual.uid() != uid || actual.mode() & 0o777 != 0o700 {
        return Err(denied());
    }
    Ok((file, id))
}
#[cfg(feature = "d1c-process-crash-verify")]
fn private_anchor(
    path: &Path,
    expected: Option<FileId>,
    uid: u32,
    dev: u64,
) -> Result<(File, FileId)> {
    let (file, id) = checked_file(path, false)?;
    let m = file.metadata().map_err(io)?;
    if id.dev != dev
        || m.uid() != uid
        || m.mode() & 0o777 != 0o600
        || expected.is_some_and(|old| old != id)
    {
        return Err(denied());
    }
    Ok((file, id))
}
#[cfg(feature = "d1c-process-crash-verify")]
impl<'p> DisposableReadParent<'p> {
    pub fn create(path: &'p Path, scope: FixtureScope, g: &mut RequestGrant<'_>) -> Result<Self> {
        scope.validate()?;
        if !path.is_absolute()
            || path.components().any(|c| {
                matches!(
                    c,
                    std::path::Component::ParentDir | std::path::Component::CurDir
                )
            })
        {
            return Err(denied());
        }
        let parent = path.parent().ok_or_else(denied)?;
        let m = fs::symlink_metadata(parent).map_err(io)?;
        if !m.file_type().is_dir() {
            return Err(denied());
        }
        let parent_id = FileId::from(&m);
        let held_parent = check_dir(parent, parent_id)?;
        g.consume_work(units(path.as_os_str().as_bytes().len())?)?;
        let mut builder = DirBuilder::new();
        builder.mode(0o700);
        builder.create(path).map_err(io)?;
        let created = fs::symlink_metadata(path).map_err(io)?;
        let (directory, id) = private_dir(
            path,
            Some(FileId::from(&created)),
            created.uid(),
            parent_id.dev,
        )?;
        check_dir(parent, parent_id)?;
        drop(held_parent);
        Ok(Self {
            path,
            directory,
            id,
            uid: created.uid(),
            scope,
        })
    }
    fn validate(&self, g: &mut RequestGrant<'_>) -> Result<()> {
        self.scope.validate()?;
        g.consume_work(1)?;
        let m = self.directory.metadata().map_err(io)?;
        if FileId::from(&m) != self.id || m.uid() != self.uid || m.mode() & 0o777 != 0o700 {
            return Err(denied());
        }
        private_dir(self.path, Some(self.id), self.uid, self.id.dev)?;
        Ok(())
    }
    /// Capture actual descriptor identities while the original cooperative
    /// writer holds its exclusive anchor lock. A free/shared-only anchor
    /// refuses capture, as does any pre-existing parent adoption.
    pub fn capture_live<'r>(
        &'r self,
        g: &mut RequestGrant<'_>,
    ) -> Result<CapturedFixtureRead<'r, 'p>> {
        self.validate(g)?;
        let captured = path_call(self.path, Parent::Root, Some("store"), g, |root, g| {
            let (root_file, root_id) = private_dir(root, None, self.uid, self.id.dev)?;
            let mut read_dir = |role| {
                path_call(root, role, None, g, |p, _| {
                    private_dir(p, None, self.uid, self.id.dev)
                })
            };
            let (manifests, man_id) = read_dir(Parent::Manifests)?;
            let (data, data_id) = read_dir(Parent::Data)?;
            let (wal, wal_id) = read_dir(Parent::Wal)?;
            let (anchor, anchor_id) = path_call(root, Parent::Root, Some("lock"), g, |p, _| {
                private_anchor(p, None, self.uid, self.id.dev)
            })?;
            match anchor.try_lock_shared() {
                Err(TryLockError::WouldBlock) => {}
                Err(TryLockError::Error(e)) => return Err(io(e)),
                Ok(()) => return Err(denied()),
            };
            Ok(CapturedFixtureRead {
                parent: self,
                directories: [root_file, manifests, data, wal],
                ids: [root_id, man_id, data_id, wal_id],
                anchor,
                anchor_id,
            })
        })?;
        captured.validate(g)?;
        Ok(captured)
    }
}
/// Move-only original read-only descriptors captured during the known writer
/// lifetime. This is not a RootWitness or a root adoption capability.
#[cfg(feature = "d1c-process-crash-verify")]
pub struct CapturedFixtureRead<'r, 'p> {
    parent: &'r DisposableReadParent<'p>,
    directories: [File; 4],
    ids: [FileId; 4],
    anchor: File,
    anchor_id: FileId,
}
#[cfg(feature = "d1c-process-crash-verify")]
impl<'r, 'p> CapturedFixtureRead<'r, 'p> {
    fn validate(&self, g: &mut RequestGrant<'_>) -> Result<()> {
        self.parent.validate(g)?;
        for (directory, expected) in self.directories.iter().zip(self.ids) {
            g.consume_work(1)?;
            let m = directory.metadata().map_err(io)?;
            if FileId::from(&m) != expected
                || m.uid() != self.parent.uid
                || m.mode() & 0o777 != 0o700
            {
                return Err(denied());
            }
        }
        let held = self.anchor.metadata().map_err(io)?;
        if FileId::from(&held) != self.anchor_id
            || held.nlink() != 1
            || held.uid() != self.parent.uid
            || held.mode() & 0o777 != 0o600
        {
            return Err(denied());
        }
        path_call(
            self.parent.path,
            Parent::Root,
            Some("store"),
            g,
            |root, g| {
                private_dir(root, Some(self.ids[0]), self.parent.uid, self.parent.id.dev)?;
                for role in [Parent::Manifests, Parent::Data, Parent::Wal] {
                    path_call(root, role, None, g, |p, _| {
                        private_dir(
                            p,
                            Some(self.ids[role.index()]),
                            self.parent.uid,
                            self.parent.id.dev,
                        )
                        .map(|_| ())
                    })?;
                }
                path_call(root, Parent::Root, Some("lock"), g, |p, _| {
                    private_anchor(p, Some(self.anchor_id), self.parent.uid, self.parent.id.dev)
                        .map(|_| ())
                })
            },
        )?;
        self.parent.validate(g)
    }
    /// Obtain only a genuine shared read lock on the same captured anchor.
    /// Busy while the former writer remains live; no exclusive/writer lock
    /// or Fence can be constructed from these descriptors.
    pub fn acquire_read<'c>(
        &'c self,
        g: &mut RequestGrant<'_>,
    ) -> Result<FixtureReadInspection<'c, 'r, 'p>> {
        self.validate(g)?;
        let lock = path_call(
            self.parent.path,
            Parent::Root,
            Some("store"),
            g,
            |root, g| {
                path_call(root, Parent::Root, Some("lock"), g, |p, _| {
                    let (lock, _) = private_anchor(
                        p,
                        Some(self.anchor_id),
                        self.parent.uid,
                        self.parent.id.dev,
                    )?;
                    match lock.try_lock_shared() {
                        Ok(()) => Ok(lock),
                        Err(TryLockError::WouldBlock) => {
                            Err(err(ErrorCode::Busy, OperationPhase::Admission))
                        }
                        Err(TryLockError::Error(e)) => Err(io(e)),
                    }
                })
            },
        )?;
        let inspection = FixtureReadInspection {
            captured: self,
            lock,
        };
        inspection.validate(g)?;
        Ok(inspection)
    }
}
/// Exact named original member presence/identity captured while the original
/// writer still holds the exclusive anchor. No bytes are read at capture and
/// the file descriptor is kept to prevent inode reuse until disposal.
#[cfg(feature = "d1c-process-crash-verify")]
pub struct FixtureReadTarget<'c, 'r, 'p, 'a> {
    captured: &'c CapturedFixtureRead<'r, 'p>,
    parent: Parent,
    name: ByteBuffer<'a>,
    original: Option<(File, FileId)>,
}
#[cfg(feature = "d1c-process-crash-verify")]
impl FixtureReadTarget<'_, '_, '_, '_> {
    pub fn present(&self) -> bool {
        self.original.is_some()
    }
    fn name(&self) -> Result<Name<'_>> {
        Ok(Name {
            parent: self.parent,
            text: core::str::from_utf8(self.name.as_slice()).map_err(|_| invalid())?,
        })
    }
    pub fn release_checked(self) -> Result<()> {
        drop(self.original);
        self.name.into_charged().release_checked()
    }
}
#[cfg(feature = "d1c-process-crash-verify")]
impl<'r, 'p> CapturedFixtureRead<'r, 'p> {
    pub fn capture_target<'c, 'a>(
        &'c self,
        name: Name<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<FixtureReadTarget<'c, 'r, 'p, 'a>> {
        self.validate(g)?;
        let original = path_call(
            self.parent.path,
            Parent::Root,
            Some("store"),
            g,
            |root, g| {
                // Reconfirm live exclusive writer both before and after capturing
                // the member identity, using a separate read-only anchor handle.
                let busy = |g: &mut RequestGrant<'a>| {
                    path_call(root, Parent::Root, Some("lock"), g, |p, _| {
                        let (anchor, _) = private_anchor(
                            p,
                            Some(self.anchor_id),
                            self.parent.uid,
                            self.parent.id.dev,
                        )?;
                        match anchor.try_lock_shared() {
                            Err(TryLockError::WouldBlock) => Ok(()),
                            Err(TryLockError::Error(e)) => Err(io(e)),
                            Ok(()) => Err(denied()),
                        }
                    })
                };
                busy(g)?;
                let observe = |g: &mut RequestGrant<'a>| {
                    path_call(root, name.parent, Some(name.text), g, |p, _| {
                        match fs::symlink_metadata(p) {
                            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
                            Err(e) => return Err(io(e)),
                            Ok(_) => {}
                        }
                        let (file, id) = checked_file(p, false)?;
                        let m = file.metadata().map_err(io)?;
                        if id.dev != self.parent.id.dev
                            || m.uid() != self.parent.uid
                            || m.mode() & 0o777 != 0o600
                        {
                            return Err(denied());
                        }
                        Ok(Some((file, id)))
                    })
                };
                let original = observe(g)?;
                let recheck = observe(g)?;
                if original.as_ref().map(|(_, id)| *id) != recheck.as_ref().map(|(_, id)| *id) {
                    return Err(denied());
                }
                busy(g)?;
                Ok(original)
            },
        )?;
        self.validate(g)?;
        g.consume_work(units(name.text.len())?)?;
        let mut retained_name = ByteBuffer::allocate(g, units(name.text.len())?, false)?;
        if let Err(e) = retained_name.try_extend_from_slice(name.text.as_bytes()) {
            retained_name.into_charged().release_checked()?;
            return Err(e);
        }
        Ok(FixtureReadTarget {
            captured: self,
            parent: name.parent,
            name: retained_name,
            original,
        })
    }
    pub fn capture_slot<'c, 'a>(
        &'c self,
        slot: Slot,
        g: &mut RequestGrant<'a>,
    ) -> Result<FixtureReadTarget<'c, 'r, 'p, 'a>> {
        self.capture_target(slot.name(), g)
    }
}
/// Selected process-only retained shared-lock inspection. No conversion into
/// a FixtureRoot, Fence, RootWitness, existing synchronized member, or
/// production provider.
#[cfg(feature = "d1c-process-crash-verify")]
pub struct FixtureReadInspection<'c, 'r, 'p> {
    captured: &'c CapturedFixtureRead<'r, 'p>,
    lock: File,
}
/// Charged read-only member on the original captured root. Deliberately
/// distinct from ExistingMember (which claims newly established sync).
#[cfg(feature = "d1c-process-crash-verify")]
pub struct FixtureReadMember<'c, 'r, 'p, 'a> {
    captured: &'c CapturedFixtureRead<'r, 'p>,
    parent: Parent,
    id: FileId,
    file: File,
    name: ByteBuffer<'a>,
    bytes: ByteBuffer<'a>,
}
#[cfg(feature = "d1c-process-crash-verify")]
impl FixtureReadMember<'_, '_, '_, '_> {
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        drop(self.file);
        self.bytes
            .into_charged()
            .release_checked()
            .and(self.name.into_charged().release_checked())
    }
}
#[cfg(feature = "d1c-process-crash-verify")]
impl<'c, 'r, 'p> FixtureReadInspection<'c, 'r, 'p> {
    /// Compare only the explicitly captured synthetic fixture provider label.
    /// This does not certify a media/provider tuple or writable authority.
    pub fn fixture_provider_matches(&self, expected_provider: [u8; 16]) -> bool {
        self.captured.parent.scope.provider == expected_provider
    }
    fn validate(&self, g: &mut RequestGrant<'_>) -> Result<()> {
        self.captured.validate(g)?;
        let m = self.lock.metadata().map_err(io)?;
        if FileId::from(&m) != self.captured.anchor_id
            || m.nlink() != 1
            || m.uid() != self.captured.parent.uid
            || m.mode() & 0o777 != 0o600
        {
            return Err(denied());
        }
        Ok(())
    }
    fn member_path<'a, T>(
        &self,
        name: Name<'_>,
        g: &mut RequestGrant<'a>,
        f: impl FnOnce(&Path, &mut RequestGrant<'a>) -> Result<T>,
    ) -> Result<T> {
        path_call(
            self.captured.parent.path,
            Parent::Root,
            Some("store"),
            g,
            |root, g| path_call(root, name.parent, Some(name.text), g, f),
        )
    }
    fn member_file(&self, path: &Path) -> Result<(File, FileId)> {
        let (file, id) = checked_file(path, false)?;
        let m = file.metadata().map_err(io)?;
        if id.dev != self.captured.parent.id.dev
            || m.uid() != self.captured.parent.uid
            || m.mode() & 0o777 != 0o600
        {
            return Err(denied());
        }
        Ok((file, id))
    }
    /// Inspect only the exact current named member; no discovery or sync.
    fn read_member<'a>(
        &self,
        name: Name<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Option<FixtureReadMember<'c, 'r, 'p, 'a>>> {
        self.validate(g)?;
        let result = self.member_path(name, g, |path, g| {
            match fs::symlink_metadata(path) {
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
                Err(e) => return Err(io(e)),
                Ok(_) => {}
            }
            let (file, id) = self.member_file(path)?;
            let length = file.metadata().map_err(io)?.len();
            g.check_input_bytes(length)?;
            g.consume_work(length)?;
            let mut bytes = ByteBuffer::allocate(g, length, false)?;
            let read = (|| {
                for _ in 0..length {
                    bytes.try_push(0)?;
                }
                let mut at = 0usize;
                while at < bytes.len() {
                    g.consume_work(1)?;
                    match file.read_at(&mut bytes.as_mut_slice()[at..], units(at)?) {
                        Ok(0) => return Err(unresolved()),
                        Ok(n) => at = at.checked_add(n).ok_or_else(overflow)?,
                        Err(e) if e.kind() == ErrorKind::Interrupted => {}
                        Err(e) => return Err(io(e)),
                    }
                }
                let (current, current_id) = self.member_file(path)?;
                if current_id != id || current.metadata().map_err(io)?.len() != length {
                    return Err(denied());
                }
                g.consume_work(units(name.text.len())?)?;
                let mut retained_name = ByteBuffer::allocate(g, units(name.text.len())?, false)?;
                if let Err(e) = retained_name.try_extend_from_slice(name.text.as_bytes()) {
                    retained_name.into_charged().release_checked()?;
                    return Err(e);
                }
                Ok(retained_name)
            })();
            let retained_name = match read {
                Ok(n) => n,
                Err(e) => {
                    bytes.into_charged().release_checked()?;
                    return Err(e);
                }
            };
            Ok(Some(FixtureReadMember {
                captured: self.captured,
                parent: name.parent,
                id,
                file,
                name: retained_name,
                bytes,
            }))
        })?;
        if let Err(e) = self.validate(g) {
            if let Some(member) = result {
                member.release_checked()?;
            }
            return Err(e);
        }
        match result {
            Some(member) => {
                if let Err(e) = self.recheck(&member, g) {
                    member.release_checked()?;
                    return Err(e);
                }
                Ok(Some(member))
            }
            None => {
                self.recheck_absent(name, g)?;
                Ok(None)
            }
        }
    }
    /// Read only a target identity/absence captured while the exclusive
    /// original writer remained live. A byte-identical replacement before
    /// first read is refused, not silently accepted as the same member.
    pub fn read_captured<'a>(
        &self,
        target: &FixtureReadTarget<'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Option<FixtureReadMember<'c, 'r, 'p, 'a>>> {
        self.recheck_target(target, g)?;
        let result = self.read_member(target.name()?, g)?;
        let matches = match (&target.original, &result) {
            (None, None) => true,
            (Some((_, id)), Some(m)) => *id == m.id,
            _ => false,
        };
        if !matches {
            if let Some(member) = result {
                member.release_checked()?;
            }
            return Err(denied());
        }
        if let Err(e) = self.recheck_target(target, g) {
            if let Some(member) = result {
                member.release_checked()?;
            }
            return Err(e);
        }
        Ok(result)
    }
    pub fn recheck_target<'a>(
        &self,
        target: &FixtureReadTarget<'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.validate(g)?;
        if !core::ptr::eq(self.captured, target.captured) || !target.name.same_ledger(g) {
            return Err(denied());
        }
        let name = target.name()?;
        if let Some((original, id)) = &target.original {
            let original_meta = original.metadata().map_err(io)?;
            if FileId::from(&original_meta) != *id
                || original_meta.nlink() != 1
                || original_meta.uid() != self.captured.parent.uid
                || original_meta.mode() & 0o777 != 0o600
            {
                return Err(denied());
            }
            self.member_path(name, g, |p, _| {
                let (_, current_id) = self.member_file(p)?;
                if current_id != *id {
                    return Err(denied());
                }
                Ok(())
            })?;
            self.validate(g)
        } else {
            self.recheck_absent(name, g)
        }
    }
    fn recheck_absent(&self, name: Name<'_>, g: &mut RequestGrant<'_>) -> Result<()> {
        self.validate(g)?;
        self.member_path(name, g, |p, _| match fs::symlink_metadata(p) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            _ => Err(denied()),
        })?;
        self.validate(g)
    }
    pub fn recheck<'a>(
        &self,
        member: &FixtureReadMember<'_, '_, '_, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.validate(g)?;
        if !core::ptr::eq(self.captured, member.captured)
            || !member.name.same_ledger(g)
            || !member.bytes.same_ledger(g)
        {
            return Err(denied());
        }
        let n = units(member.bytes.len())?;
        let original = member.file.metadata().map_err(io)?;
        if FileId::from(&original) != member.id
            || original.nlink() != 1
            || original.len() != n
            || original.uid() != self.captured.parent.uid
            || original.mode() & 0o777 != 0o600
        {
            return Err(denied());
        }
        let text = core::str::from_utf8(member.name.as_slice()).map_err(|_| invalid())?;
        let name = Name {
            parent: member.parent,
            text,
        };
        self.member_path(name, g, |path, g| {
            let (file, id) = self.member_file(path)?;
            if id != member.id || file.metadata().map_err(io)?.len() != n {
                return Err(denied());
            }
            g.check_input_bytes(n)?;
            g.consume_work(n)?;
            let mut scratch = [0u8; 4096];
            let mut at = 0usize;
            while at < member.bytes.len() {
                g.consume_work(1)?;
                let want = (member.bytes.len() - at).min(scratch.len());
                match file.read_at(&mut scratch[..want], units(at)?) {
                    Ok(0) => return Err(unresolved()),
                    Ok(n) => {
                        let end = at.checked_add(n).ok_or_else(overflow)?;
                        if scratch[..n] != member.bytes.as_slice()[at..end] {
                            return Err(denied());
                        }
                        at = end;
                    }
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(e) => return Err(io(e)),
                }
            }
            let (current, current_id) = self.member_file(path)?;
            if current_id != member.id || current.metadata().map_err(io)?.len() != n {
                return Err(denied());
            }
            Ok(())
        })?;
        self.validate(g)
    }
}

fn lock(f: &File) -> Result<()> {
    match f.try_lock() {
        Ok(()) => Ok(()),
        Err(TryLockError::WouldBlock) => Err(err(ErrorCode::Busy, OperationPhase::Admission)),
        Err(TryLockError::Error(e)) => Err(io(e)),
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Binding {
    root: FileId,
    provider: [u8; 16],
    qualification: u64,
    fence: u64,
    sequence: u64,
}
/// Inert exact original root/fence identity, without constructors or I/O authority.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RootWitness {
    root: FileId,
    provider: [u8; 16],
    qualification: u64,
    fence: u64,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct WalWitness {
    root: RootWitness,
    file: FileId,
}
/// Exact retained existing physical bytes after newly observed file and
/// original parent synchronization. Not a durable or logical readiness proof.
pub struct ExistingMember<'a> {
    root: RootWitness,
    parent: Parent,
    parent_id: FileId,
    file_id: FileId,
    file: File,
    name: ByteBuffer<'a>,
    bytes: ByteBuffer<'a>,
}
impl<'a> ExistingMember<'a> {
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
    pub fn name_bytes(&self) -> &[u8] {
        self.name.as_slice()
    }
    pub fn parent(&self) -> Parent {
        self.parent
    }
    pub fn root_witness(&self) -> RootWitness {
        self.root
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.name.same_ledger(grant) && self.bytes.same_ledger(grant)
    }
    pub fn release_checked(self) -> Result<()> {
        drop(self.file);
        let r = self.bytes.into_charged().release_checked();
        self.name.into_charged().release_checked()?;
        r
    }
}
/// Opaque live reachable WAL file issued only after exclusive create and
/// original file and parent barrier. File is held to prevent inode reuse.
pub struct ActiveWal<'n> {
    origin: OperationReceipt<'n>,
    file: File,
}
impl ActiveWal<'_> {
    pub const fn target(&self) -> Name<'_> {
        self.origin.name
    }
    pub fn witness(&self) -> WalWitness {
        let b = self.origin.binding;
        WalWitness {
            root: RootWitness {
                root: b.root,
                provider: b.provider,
                qualification: b.qualification,
                fence: b.fence,
            },
            file: self.origin.file,
        }
    }
    pub const fn initial_extent(&self) -> u64 {
        self.origin.content_length
    }
}
/// Retained read-only member after consuming the only ActiveWal handle.
/// No conversion to append authority or logical terminal.
/// ```compile_fail
/// fn fake(member: samueldb_platform::ExistingMember<'_>) {
///     let _ = samueldb_platform::RetiredWal { member };
/// }
/// ```
pub struct RetiredWal<'a> {
    member: ExistingMember<'a>,
}
impl<'a> RetiredWal<'a> {
    pub fn bytes(&self) -> &[u8] {
        self.member.bytes()
    }
    pub fn recheck(&self, fence: &Fence<'_, '_>, g: &mut RequestGrant<'a>) -> Result<()> {
        fence.recheck_existing(&self.member, g)
    }
    pub fn release_checked(self) -> Result<()> {
        self.member.release_checked()
    }
}
/// Move-only exact append prefix observation; no file barrier claim.
pub struct ConfirmedAppend {
    binding: Binding,
    file: FileId,
    offset: u64,
    end: u64,
}
pub enum AppendProgress {
    NoSubmission,
    Complete(ConfirmedAppend),
    Unknown { confirmed_end: u64 },
}
/// Exact successful file synchronization of original append; caller cannot
/// construct or rebind it. Namespace was proved separately at WAL creation.
pub struct AppendBarrier {
    binding: Binding,
    file: FileId,
    offset: u64,
    end: u64,
}
impl AppendBarrier {
    pub const fn offset(&self) -> u64 {
        self.offset
    }
    pub const fn end(&self) -> u64 {
        self.end
    }
}
/// Move-only queued request. A later fence cannot execute it, even with equal
/// names, expected payload or caller descriptor.
pub struct PreparedReplace<'n> {
    binding: Binding,
    candidate: Name<'n>,
    slot: Slot,
    payload: &'n [u8],
}
/// Both actual observations from one original synchronous operation. Private
/// construction; logical commit/transaction acknowledgement not represented.
pub struct OperationReceipt<'n> {
    binding: Binding,
    name: Name<'n>,
    file: FileId,
    // Retain the original opened file, preventing inode reuse while the receipt exists.
    file_handle: File,
    content_length: u64,
    namespace_parent: FileId,
}
impl OperationReceipt<'_> {
    pub const fn sequence(&self) -> u64 {
        self.binding.sequence
    }
    pub const fn fence_generation(&self) -> u64 {
        self.binding.fence
    }
    pub const fn target(&self) -> Name<'_> {
        self.name
    }
    pub const fn content_length(&self) -> u64 {
        self.content_length
    }
}
/// Exposed only as observation from a real successful same-fence operation.
/// Production durability remains unsupported; these are local fixture facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MechanicsEvidence {
    exact_file_and_extent: bool,
    same_parent_namespace: bool,
    file_sync_returned: bool,
    directory_sync_returned: bool,
}
impl MechanicsEvidence {
    pub const fn exact_file_and_extent(self) -> bool {
        self.exact_file_and_extent
    }
    pub const fn same_parent_namespace(self) -> bool {
        self.same_parent_namespace
    }
    pub const fn file_sync_returned(self) -> bool {
        self.file_sync_returned
    }
    pub const fn directory_sync_returned(self) -> bool {
        self.directory_sync_returned
    }
}
#[allow(clippy::large_enum_variant)] // avoid hidden heap box
pub enum ReadOutcome<'a> {
    Complete(ByteBuffer<'a>),
    ShortEof { observed: u64 },
}
pub struct Fence<'r, 'p> {
    root: &'r mut FixtureRoot<'p>,
    anchor: File,
    generation: u64,
    sequence: u64,
    pending: Option<u64>,
    // A positive completed write is not a barrier. Retain this exact
    // original obligation until actual sync; dropping the fence poisons.
    pending_append: Option<Binding>,
}
impl Fence<'_, '_> {
    fn live(&self, g: &mut RequestGrant<'_>) -> Result<()> {
        if self.root.poisoned {
            return Err(unresolved());
        }
        if FileId::from(&self.anchor.metadata().map_err(io)?) != self.root.anchor {
            return Err(denied());
        }
        check_dir(self.root.path, self.root.parents[0])?;
        path_call(self.root.path, Parent::Root, Some("lock"), g, |p, _| {
            let m = fs::symlink_metadata(p).map_err(io)?;
            if !m.file_type().is_file() || m.nlink() != 1 || FileId::from(&m) != self.root.anchor {
                return Err(denied());
            }
            Ok(())
        })
    }
    fn binding(&self) -> Binding {
        Binding {
            root: self.root.parents[0],
            provider: self.root.scope.provider,
            qualification: self.root.scope.qualification_generation,
            fence: self.generation,
            sequence: self.sequence,
        }
    }
    fn next(&mut self, g: &mut RequestGrant<'_>) -> Result<Binding> {
        if let Err(e) = self.live(g) {
            self.root.poisoned = true;
            return Err(e);
        }
        if self.pending.is_some() || self.pending_append.is_some() {
            return Err(err(ErrorCode::Busy, OperationPhase::Admission));
        }
        self.sequence = self.sequence.checked_add(1).ok_or_else(overflow)?;
        Ok(self.binding())
    }
    fn parent(&self, role: Parent, g: &mut RequestGrant<'_>) -> Result<File> {
        path_call(self.root.path, role, None, g, |p, _| {
            check_dir(p, self.root.parents[role.index()])
        })
    }
    pub fn root_witness(&self) -> RootWitness {
        let b = self.binding();
        RootWitness {
            root: b.root,
            provider: b.provider,
            qualification: b.qualification,
            fence: b.fence,
        }
    }
    /// Explicit uncertain fixture cleanup fence; never reactivates root.
    pub fn fence_unresolved(&mut self) {
        self.root.poisoned = true
    }
    pub fn scope_matches(&self, provider: [u8; 16], qualification: u64) -> bool {
        self.root.scope.provider == provider
            && self.root.scope.qualification_generation == qualification
    }
    pub fn is_current(&self) -> bool {
        !self.root.poisoned
            && self.root.last_fence == self.generation
            && self
                .anchor
                .metadata()
                .is_ok_and(|m| FileId::from(&m) == self.root.anchor)
            && fs::symlink_metadata(self.root.path)
                .is_ok_and(|m| m.file_type().is_dir() && FileId::from(&m) == self.root.parents[0])
    }
    pub fn owns_wal(&self, wal: &ActiveWal<'_>) -> bool {
        self.is_current()
            && wal.origin.binding.root == self.root.parents[0]
            && wal.origin.binding.provider == self.root.scope.provider
            && wal.origin.binding.qualification == self.root.scope.qualification_generation
            && wal.origin.binding.fence == self.generation
            && wal
                .file
                .metadata()
                .is_ok_and(|m| FileId::from(&m) == wal.origin.file && m.nlink() == 1)
    }
    /// Exact current prefix of one actual already-reachable active WAL.
    /// No sequence advance, append or synchronization evidence minted.
    pub fn check_wal_prefix(
        &self,
        wal: &ActiveWal<'_>,
        prefix: &[u8],
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        self.check_wal_bytes(wal, prefix, true, g)
    }
    /// Independently compare initial fixed physical header bytes without
    /// inferring completeness of the remaining file.
    pub fn check_wal_initial_header(
        &self,
        wal: &ActiveWal<'_>,
        header: &[u8; 64],
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        self.check_wal_bytes(wal, header, false, g)
    }
    fn check_wal_bytes(
        &self,
        wal: &ActiveWal<'_>,
        prefix: &[u8],
        require_exact: bool,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        self.live(g)?;
        self.check_wal(wal, g)?;
        let length = units(prefix.len())?;
        g.check_input_bytes(length)?;
        g.consume_work(length)?;
        let extent = self.wal_extent(wal)?;
        if extent < length || (require_exact && extent != length) {
            return Err(denied());
        }
        // Fixed scratch size bounds polling latency, not semantic extent.
        let mut scratch = [0u8; 4096];
        let mut at = 0_usize;
        let mut equal = true;
        while at < prefix.len() {
            let want = (prefix.len() - at).min(scratch.len());
            g.consume_work(1)?;
            match wal.file.read_at(&mut scratch[..want], units(at)?) {
                Ok(0) => return Err(unresolved()),
                Ok(n) => {
                    for (a, b) in scratch[..n].iter().zip(&prefix[at..at + n]) {
                        equal &= a == b
                    }
                    at = at.checked_add(n).ok_or_else(overflow)?;
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(io(e)),
            }
        }
        self.check_wal(wal, g)?;
        if !equal || self.wal_extent(wal)? != extent {
            return Err(denied());
        }
        Ok(())
    }
    /// Independently inspect actual existing immutable/member target under the
    /// retained closed root and freshly acquired fence. Missing means only
    /// that this exact name is absent in the checked namespace. No creation,
    /// truncation, discovery or logical readiness follows.
    pub fn inspect_existing<'a>(
        &mut self,
        name: Name<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Option<ExistingMember<'a>>> {
        self.inspect_existing_inner(name, g)
    }
    pub fn inspect_slot<'a>(
        &mut self,
        slot: Slot,
        g: &mut RequestGrant<'a>,
    ) -> Result<Option<ExistingMember<'a>>> {
        self.inspect_existing_inner(slot.name(), g)
    }
    fn inspect_existing_inner<'a>(
        &mut self,
        name: Name<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Option<ExistingMember<'a>>> {
        self.next(g)?;
        let parent = self.parent(name.parent, g)?;
        // Keep the result outside path_call: if settling the temporary path
        // itself fails, the retained member still has an explicit disposer.
        let mut candidate = None;
        let checked = path_call(
            self.root.path,
            name.parent,
            Some(name.text),
            g,
            |path, g| {
                match fs::symlink_metadata(path) {
                    Err(e) if e.kind() == ErrorKind::NotFound => {
                        self.parent(name.parent, g)?;
                        return Ok(());
                    }
                    Err(e) => return Err(io(e)),
                    Ok(_) => {}
                }
                let (f, id) = checked_file(path, false)?;
                let length = f.metadata().map_err(io)?.len();
                g.check_input_bytes(length)?;
                g.consume_work(length)?;
                let mut bytes = ByteBuffer::allocate(g, length, false)?;
                let checked_bytes = (|| {
                    for _ in 0..length {
                        bytes.try_push(0)?;
                    }
                    let mut at = 0usize;
                    while at < bytes.len() {
                        g.consume_work(1)?;
                        match f.read_at(&mut bytes.as_mut_slice()[at..], units(at)?) {
                            Ok(0) => return Err(unresolved()),
                            Ok(n) => at = at.checked_add(n).ok_or_else(overflow)?,
                            Err(e) if e.kind() == ErrorKind::Interrupted => {}
                            Err(e) => return Err(io(e)),
                        }
                    }
                    // Synchronous readback alone is not a persistence fact.
                    f.sync_all().map_err(io)?;
                    self.parent(name.parent, g)?;
                    parent.sync_all().map_err(io)?;
                    let (current, current_id) = checked_file(path, false)?;
                    if current_id != id || current.metadata().map_err(io)?.len() != length {
                        return Err(denied());
                    }
                    g.consume_work(units(name.text.len())?)?;
                    let mut retained_name =
                        ByteBuffer::allocate(g, units(name.text.len())?, false)?;
                    if let Err(e) = retained_name.try_extend_from_slice(name.text.as_bytes()) {
                        retained_name.into_charged().release_checked()?;
                        return Err(e);
                    }
                    Ok(retained_name)
                })();
                let retained_name = match checked_bytes {
                    Ok(name) => name,
                    Err(e) => {
                        bytes.into_charged().release_checked()?;
                        return Err(e);
                    }
                };
                candidate = Some(ExistingMember {
                    root: self.root_witness(),
                    parent: name.parent,
                    parent_id: self.root.parents[name.parent.index()],
                    file_id: id,
                    file: f,
                    name: retained_name,
                    bytes,
                });
                Ok(())
            },
        );
        if let Err(e) = checked {
            if let Some(member) = candidate {
                member.release_checked()?;
            }
            return Err(e);
        }
        match candidate {
            Some(member) => {
                if let Err(e) = self.recheck_existing(&member, g) {
                    member.release_checked()?;
                    return Err(e);
                }
                Ok(Some(member))
            }
            None => {
                self.live(g)?;
                self.parent(name.parent, g)?;
                path_call(self.root.path, name.parent, Some(name.text), g, |p, _| {
                    prove_absent(p)
                })?;
                self.parent(name.parent, g)?;
                self.live(g)?;
                Ok(None)
            }
        }
    }
    /// Recheck retained original handle and actual current name; never permits
    /// replacement of an independently mutable target or a successor alias.
    pub fn recheck_existing(
        &self,
        member: &ExistingMember<'_>,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        if !member.same_ledger(&*g)
            || member.root != self.root_witness()
            || member.parent_id != self.root.parents[member.parent.index()]
        {
            return Err(denied());
        }
        self.live(g)?;
        let held = member.file.metadata().map_err(io)?;
        let length = units(member.bytes.len())?;
        if FileId::from(&held) != member.file_id || held.len() != length || held.nlink() != 1 {
            return Err(denied());
        }
        let name = core::str::from_utf8(member.name.as_slice()).map_err(|_| invalid())?;
        let _ = self.parent(member.parent, g)?;
        path_call(self.root.path, member.parent, Some(name), g, |p, g| {
            let (f, id) = checked_file(p, false)?;
            if id != member.file_id || f.metadata().map_err(io)?.len() != length {
                return Err(denied());
            }
            g.check_input_bytes(length)?;
            g.consume_work(length)?;
            let mut scratch = [0u8; 4096];
            let mut at = 0_usize;
            let mut equal = true;
            while at < member.bytes.len() {
                g.consume_work(1)?;
                let want = (member.bytes.len() - at).min(scratch.len());
                match f.read_at(&mut scratch[..want], units(at)?) {
                    Ok(0) => return Err(unresolved()),
                    Ok(n) => {
                        equal &= scratch[..n] == member.bytes.as_slice()[at..at + n];
                        at = at.checked_add(n).ok_or_else(overflow)?;
                    }
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(e) => return Err(io(e)),
                }
            }
            if !equal || f.metadata().map_err(io)?.len() != length {
                return Err(denied());
            }
            let (current, current_id) = checked_file(p, false)?;
            if current_id != member.file_id || current.metadata().map_err(io)?.len() != length {
                return Err(denied());
            }
            let _ = self.parent(member.parent, g)?;
            Ok(())
        })?;
        self.live(g)
    }
    /// Close the sole append handle after independent exact byte comparison.
    /// Retain the read-only member and real same-root file/parent observations;
    /// the caller cannot regain append authority from the result.
    /// Any refusal consumes the old handle as well, never retries or reopens it.
    pub fn retire_wal<'a>(
        &mut self,
        wal: ActiveWal<'_>,
        exact: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<RetiredWal<'a>> {
        if self.pending.is_some() || self.pending_append.is_some() {
            return Err(denied());
        }
        self.check_wal_prefix(&wal, exact, g)?;
        let member = self.inspect_existing(wal.target(), g)?.ok_or_else(denied)?;
        if member.file_id != wal.origin.file || member.bytes() != exact {
            member.release_checked()?;
            return Err(denied());
        }
        if let Err(e) = self.recheck_existing(&member, g) {
            member.release_checked()?;
            return Err(e);
        }
        drop(wal);
        Ok(RetiredWal { member })
    }
    /// Recheck a parity slot originally proven absent without changing sequence.
    pub fn recheck_absent_slot(&self, slot: Slot, g: &mut RequestGrant<'_>) -> Result<()> {
        self.live(g)?;
        let name = slot.name();
        let _ = self.parent(name.parent, g)?;
        path_call(self.root.path, name.parent, Some(name.text), g, |p, _| {
            prove_absent(p)
        })
    }
    pub fn wal_extent(&self, wal: &ActiveWal<'_>) -> Result<u64> {
        if !self.owns_wal(wal) {
            return Err(denied());
        }
        Ok(wal.file.metadata().map_err(io)?.len())
    }
    pub fn create_active_wal<'n>(
        &mut self,
        name: Name<'n>,
        header: &[u8],
        g: &mut RequestGrant<'_>,
    ) -> Result<ActiveWal<'n>> {
        if name.parent() != Parent::Wal {
            return Err(denied());
        }
        let receipt = self.create_immutable(name, header, g)?;
        let file = path_call(self.root.path, name.parent, Some(name.text), g, |p, _| {
            let (f, id) = checked_file(p, true)?;
            if id != receipt.file {
                return Err(denied());
            }
            Ok(f)
        });
        match file {
            Ok(file) => Ok(ActiveWal {
                origin: receipt,
                file,
            }),
            Err(_) => {
                self.root.poisoned = true;
                Err(unresolved())
            }
        }
    }
    fn check_wal(&self, wal: &ActiveWal<'_>, g: &mut RequestGrant<'_>) -> Result<()> {
        if !self.owns_wal(wal) {
            return Err(denied());
        }
        let _ = self.parent(Parent::Wal, g)?;
        path_call(
            self.root.path,
            Parent::Wal,
            Some(wal.origin.name.text),
            g,
            |p, _| {
                let (_, id) = checked_file(p, false)?;
                if id != wal.origin.file {
                    return Err(denied());
                }
                Ok(())
            },
        )
    }
    /// Exact current file extent, original synchronous append, confirmed write
    /// count only. No blind retry after possibly submitted failure.
    pub fn append_wal(
        &mut self,
        wal: &ActiveWal<'_>,
        offset: u64,
        bytes: &[u8],
        g: &mut RequestGrant<'_>,
    ) -> Result<AppendProgress> {
        self.append_inner(wal, offset, bytes, g, None)
    }
    /// Explicit isolated process fixture cut on this exact original append.
    /// Execute the same real write_at loop, stopping after a strictly positive
    /// incomplete prefix. This can return only actual uncertainty/no-submission,
    /// never a completed append or barrier. Not present in ordinary D1C.
    #[cfg(feature = "d1c-process-crash-verify")]
    pub fn append_wal_interrupted_fixture(
        &mut self,
        wal: &ActiveWal<'_>,
        offset: u64,
        bytes: &[u8],
        prefix_bytes: usize,
        g: &mut RequestGrant<'_>,
    ) -> Result<AppendProgress> {
        if prefix_bytes == 0 || prefix_bytes >= bytes.len() {
            return Err(invalid());
        }
        self.append_inner(wal, offset, bytes, g, Some(prefix_bytes))
    }

    fn append_inner(
        &mut self,
        wal: &ActiveWal<'_>,
        offset: u64,
        bytes: &[u8],
        g: &mut RequestGrant<'_>,
        stop_after: Option<usize>,
    ) -> Result<AppendProgress> {
        if self.pending.is_some() || self.pending_append.is_some() {
            return Err(err(ErrorCode::Busy, OperationPhase::Admission));
        }
        let n = units(bytes.len())?;
        if n == 0 {
            return Err(invalid());
        }
        let end = offset.checked_add(n).ok_or_else(overflow)?;
        g.check_input_bytes(n)?;
        self.check_wal(wal, g)?;
        if wal.file.metadata().map_err(io)?.len() != offset {
            return Ok(AppendProgress::NoSubmission);
        }
        let binding = self.next(g)?;
        g.consume_work(n)?;
        let mut at = 0_usize;
        while at < bytes.len() {
            if g.consume_work(1).is_err() {
                if at == 0 {
                    return Ok(AppendProgress::NoSubmission);
                }
                self.root.poisoned = true;
                return Ok(AppendProgress::Unknown {
                    confirmed_end: offset.checked_add(units(at)?).ok_or_else(overflow)?,
                });
            }
            if stop_after.is_some_and(|limit| at >= limit) {
                self.root.poisoned = true;
                return Ok(AppendProgress::Unknown {
                    confirmed_end: offset.checked_add(units(at)?).ok_or_else(overflow)?,
                });
            }
            let next = offset.checked_add(units(at)?).ok_or_else(overflow)?;
            let slice_end = stop_after.unwrap_or(bytes.len()).min(bytes.len());
            match wal.file.write_at(&bytes[at..slice_end], next) {
                Ok(0) => {
                    self.root.poisoned = true;
                    return Ok(AppendProgress::Unknown {
                        confirmed_end: next,
                    });
                }
                Ok(k) => at = at.checked_add(k).ok_or_else(overflow)?,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => {
                    self.root.poisoned = true;
                    return Ok(AppendProgress::Unknown {
                        confirmed_end: next,
                    });
                }
            }
        }
        if wal.file.metadata().map(|m| m.len()).ok() != Some(end) || self.check_wal(wal, g).is_err()
        {
            self.root.poisoned = true;
            return Ok(AppendProgress::Unknown { confirmed_end: end });
        }
        self.pending_append = Some(binding);
        Ok(AppendProgress::Complete(ConfirmedAppend {
            binding,
            file: wal.origin.file,
            offset,
            end,
        }))
    }
    /// Original completed append only, exact file and offset. After failure no
    /// new file barrier proof, no new append at a guessed offset.
    pub fn barrier_append(
        &mut self,
        wal: &ActiveWal<'_>,
        append: ConfirmedAppend,
        g: &mut RequestGrant<'_>,
    ) -> Result<AppendBarrier> {
        if append.binding != self.binding()
            || self.pending_append != Some(append.binding)
            || append.file != wal.origin.file
        {
            return Err(denied());
        }
        let result = (|| {
            self.live(g)?;
            self.check_wal(wal, g)?;
            if wal.file.metadata().map_err(io)?.len() != append.end {
                return Err(unresolved());
            }
            wal.file.sync_all().map_err(io)?;
            self.check_wal(wal, g)?;
            self.live(g)?;
            if wal.file.metadata().map_err(io)?.len() != append.end {
                return Err(unresolved());
            }
            Ok(())
        })();
        if result.is_err() {
            self.root.poisoned = true;
            return Err(unresolved());
        }
        self.pending_append = None;
        Ok(AppendBarrier {
            binding: append.binding,
            file: append.file,
            offset: append.offset,
            end: append.end,
        })
    }
    pub fn check_append_barrier(&self, wal: &ActiveWal<'_>, fact: &AppendBarrier) -> bool {
        self.owns_wal(wal)
            && self.pending_append.is_none()
            && fact.binding == self.binding()
            && fact.file == wal.origin.file
            && wal.file.metadata().is_ok_and(|m| m.len() == fact.end)
    }
    /// Whole private write, exact file and directory sync before receipt.
    pub fn create_immutable<'n>(
        &mut self,
        name: Name<'n>,
        payload: &[u8],
        g: &mut RequestGrant<'_>,
    ) -> Result<OperationReceipt<'n>> {
        let n = units(payload.len())?;
        g.check_input_bytes(n)?;
        let binding = self.next(g)?;
        let parent = self.parent(name.parent, g)?;
        let mut submitted = false;
        let r = path_call(self.root.path, name.parent, Some(name.text), g, |p, g| {
            prove_absent(p)?;
            submitted = true;
            let mut f = exclusive(p)?;
            write_all_checked(&mut f, payload, g)?;
            f.sync_all().map_err(io)?;
            let id = FileId::from(&f.metadata().map_err(io)?);
            if f.metadata().map_err(io)?.len() != n {
                return Err(unresolved());
            }
            let (check, observed) = checked_file(p, false)?;
            if observed != id || check.metadata().map_err(io)?.len() != n {
                return Err(unresolved());
            }
            let _checked_parent = self.parent(name.parent, g)?;
            parent.sync_all().map_err(io)?;
            Ok(OperationReceipt {
                binding,
                name,
                file: id,
                file_handle: check,
                content_length: n,
                namespace_parent: self.root.parents[name.parent.index()],
            })
        });
        if r.is_err() && submitted {
            self.root.poisoned = true;
            return Err(unresolved());
        }
        r
    }
    pub fn prepare_replace<'n>(
        &mut self,
        candidate: Name<'n>,
        slot: Slot,
        payload: &'n [u8],
        g: &mut RequestGrant<'_>,
    ) -> Result<PreparedReplace<'n>> {
        if candidate.parent != Parent::Root {
            return Err(denied());
        }
        g.check_input_bytes(units(payload.len())?)?;
        let binding = self.next(g)?;
        self.pending = Some(binding.sequence);
        Ok(PreparedReplace {
            binding,
            candidate,
            slot,
            payload,
        })
    }
    pub fn discard_unsubmitted(
        &mut self,
        p: PreparedReplace<'_>,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        self.live(g)?;
        if p.binding != self.binding() || self.pending != Some(p.binding.sequence) {
            return Err(denied());
        }
        self.pending = None;
        Ok(())
    }
    pub fn execute_replace<'n>(
        &mut self,
        p: PreparedReplace<'n>,
        g: &mut RequestGrant<'_>,
    ) -> Result<OperationReceipt<'static>> {
        self.replace_inner(p, g, false)
    }
    fn replace_inner(
        &mut self,
        p: PreparedReplace<'_>,
        g: &mut RequestGrant<'_>,
        omit_directory: bool,
    ) -> Result<OperationReceipt<'static>> {
        if let Err(e) = self.live(g) {
            self.root.poisoned = true;
            return Err(e);
        }
        if p.binding != self.binding() || self.pending != Some(p.binding.sequence) {
            return Err(denied());
        }
        self.pending = None;
        let name = p.slot.name();
        let n = units(p.payload.len())?;
        g.check_input_bytes(n)?;
        let parent = self.parent(Parent::Root, g)?;
        let mut submitted = false;
        let r = path_call(
            self.root.path,
            Parent::Root,
            Some(p.candidate.text),
            g,
            |candidate, g| {
                prove_absent(candidate)?;
                submitted = true;
                let mut f = exclusive(candidate)?;
                write_all_checked(&mut f, p.payload, g)?;
                f.sync_all().map_err(io)?;
                let id = FileId::from(&f.metadata().map_err(io)?);
                if f.metadata().map_err(io)?.len() != n {
                    return Err(unresolved());
                }
                path_call(
                    self.root.path,
                    Parent::Root,
                    Some(name.text),
                    g,
                    |destination, g| {
                        // Existing slot if any must be a regular nonaliased file; no fallback
                        // or cross-parent replacement. Private closure excludes concurrent rename.
                        match fs::symlink_metadata(destination) {
                            Ok(_) => {
                                let _ = checked_file(destination, false)?;
                            }
                            Err(e) if e.kind() == ErrorKind::NotFound => {}
                            Err(e) => return Err(io(e)),
                        }
                        fs::rename(candidate, destination).map_err(io)?;
                        let (check, after) = checked_file(destination, false)?;
                        if id != after || check.metadata().map_err(io)?.len() != n {
                            return Err(unresolved());
                        }
                        if omit_directory {
                            return Err(unresolved());
                        }
                        let _checked_parent = self.parent(Parent::Root, g)?;
                        parent.sync_all().map_err(io)?;
                        Ok(OperationReceipt {
                            binding: p.binding,
                            name,
                            file: id,
                            file_handle: check,
                            content_length: n,
                            namespace_parent: self.root.parents[0],
                        })
                    },
                )
            },
        );
        if r.is_err() && submitted {
            self.root.poisoned = true;
            return Err(unresolved());
        }
        r
    }
    /// Recheck exact live same-fence receipt, not qualified durability.
    pub fn observe(
        &self,
        receipt: &OperationReceipt<'_>,
        g: &mut RequestGrant<'_>,
    ) -> Result<MechanicsEvidence> {
        self.live(g)?;
        if receipt.binding.root != self.root.parents[0]
            || receipt.binding.provider != self.root.scope.provider
            || receipt.binding.qualification != self.root.scope.qualification_generation
            || receipt.binding.fence != self.generation
            || receipt.binding.sequence > self.sequence
            || receipt.namespace_parent != self.root.parents[receipt.name.parent.index()]
        {
            return Err(denied());
        }
        let _ = self.parent(receipt.name.parent, g)?;
        path_call(
            self.root.path,
            receipt.name.parent,
            Some(receipt.name.text),
            g,
            |p, _| {
                let (f, id) = checked_file(p, false)?;
                let original = receipt.file_handle.metadata().map_err(io)?;
                if id != receipt.file
                    || FileId::from(&original) != receipt.file
                    || original.len() != receipt.content_length
                    || f.metadata().map_err(io)?.len() != receipt.content_length
                {
                    return Err(denied());
                }
                Ok(MechanicsEvidence {
                    exact_file_and_extent: true,
                    same_parent_namespace: true,
                    file_sync_returned: true,
                    directory_sync_returned: true,
                })
            },
        )
    }
    /// Retain a second handle to the same original verified receipt; this is
    /// not a new barrier, generation or independent authority.
    pub fn retain_receipt<'n>(
        &self,
        receipt: &OperationReceipt<'n>,
        g: &mut RequestGrant<'_>,
    ) -> Result<OperationReceipt<'n>> {
        self.observe(receipt, g)?;
        g.consume_work(1)?;
        let file_handle = receipt.file_handle.try_clone().map_err(io)?;
        Ok(OperationReceipt {
            binding: receipt.binding,
            name: receipt.name,
            file: receipt.file,
            file_handle,
            content_length: receipt.content_length,
            namespace_parent: receipt.namespace_parent,
        })
    }

    /// Read every original receipt byte without allocating or advancing an
    /// operation sequence outside the grant. Recheck actual name and identity
    /// before and after reading the original retained physical file.
    pub fn read_receipt<'a>(
        &self,
        receipt: &OperationReceipt<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ByteBuffer<'a>> {
        self.observe(receipt, g)?;
        let length = receipt.content_length;
        g.check_input_bytes(length)?;
        g.consume_work(length)?;
        let mut bytes = ByteBuffer::allocate(g, length, true)?;
        let result = (|| {
            for _ in 0..length {
                bytes.try_push(0)?;
            }
            let mut at = 0_usize;
            while at < bytes.len() {
                g.consume_work(1)?;
                match receipt
                    .file_handle
                    .read_at(&mut bytes.as_mut_slice()[at..], units(at)?)
                {
                    Ok(0) => return Err(unresolved()),
                    Ok(n) => at = at.checked_add(n).ok_or_else(overflow)?,
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    Err(e) => return Err(io(e)),
                }
            }
            self.observe(receipt, g)?;
            Ok(())
        })();
        match result {
            Ok(()) => Ok(bytes),
            Err(e) => {
                bytes.into_charged().release_checked()?;
                Err(e)
            }
        }
    }

    pub fn read_range<'a>(
        &mut self,
        name: Name<'_>,
        offset: u64,
        length: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<ReadOutcome<'a>> {
        self.read_inner(name, offset, length, g)
    }
    pub fn read_slot<'a>(
        &mut self,
        slot: Slot,
        offset: u64,
        length: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<ReadOutcome<'a>> {
        self.read_inner(slot.name(), offset, length, g)
    }
    fn read_inner<'a>(
        &mut self,
        name: Name<'_>,
        offset: u64,
        length: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<ReadOutcome<'a>> {
        offset.checked_add(length).ok_or_else(overflow)?;
        self.next(g)?;
        self.parent(name.parent, g)?;
        g.consume_work(length)?;
        let mut out = ByteBuffer::allocate(g, length, true)?;
        let read = (|| {
            for _ in 0..length {
                out.try_push(0)?;
            }
            path_call(self.root.path, name.parent, Some(name.text), g, |p, g| {
                let (mut f, id) = checked_file(p, false)?;
                let extent = f.metadata().map_err(io)?.len();
                f.seek(SeekFrom::Start(offset)).map_err(io)?;
                let mut at = 0usize;
                while at < out.len() {
                    g.consume_work(1)?;
                    match f.read(&mut out.as_mut_slice()[at..]) {
                        Ok(0) => break,
                        Ok(n) => at = at.checked_add(n).ok_or_else(overflow)?,
                        Err(e) if e.kind() == ErrorKind::Interrupted => {}
                        Err(e) => return Err(io(e)),
                    }
                }
                let (current, current_id) = checked_file(p, false)?;
                if current_id != id
                    || current.metadata().map_err(io)?.len() != extent
                    || f.metadata().map_err(io)?.len() != extent
                {
                    return Err(denied());
                }
                self.parent(name.parent, g)?;
                Ok(at)
            })
        })();
        let checked = read.and_then(|n| {
            self.live(g)?;
            Ok(n)
        });
        match checked {
            Ok(at) if at == out.len() => Ok(ReadOutcome::Complete(out)),
            Ok(at) => {
                out.into_charged().release_checked()?;
                Ok(ReadOutcome::ShortEof {
                    observed: units(at)?,
                })
            }
            Err(e) => {
                out.into_charged().release_checked()?;
                Err(e)
            }
        }
    }
    /// Terminal synchronous local read-fence disposition. Owner must already
    /// have settled all its retained members; this method cannot attest them.
    /// No pending replacement or append may escape via a successful release.
    /// A checked unlock and consumed local File are not OS close/durability
    /// evidence. Any failed close check poisons the exact original root.
    pub fn release_read_checked(
        self,
        expected: RootWitness,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let result = self
            .recheck_read_retained(expected, g)
            .and_then(|()| self.anchor.unlock().map_err(io));
        if result.is_err() {
            self.root.poisoned = true;
        }
        result
    }
    /// Recheck the actual exact cooperative fence without unlocking.
    pub fn recheck_read_retained(
        &self,
        expected: RootWitness,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        if self.root_witness() != expected
            || self.pending.is_some()
            || self.pending_append.is_some()
        {
            return Err(denied());
        }
        self.live(g)?;
        for role in [Parent::Root, Parent::Manifests, Parent::Data, Parent::Wal] {
            self.parent(role, g)?;
        }
        self.live(g)
    }
    pub const fn generation(&self) -> u64 {
        self.generation
    }
}
impl<'r, 'p> Fence<'r, 'p> {
    /// Stop all ordinary fence operations while retaining its exact exclusive
    /// cooperative lock. The caller owns the independent member drain.
    pub fn retain_read_checked(
        self,
        expected: RootWitness,
        g: &mut RequestGrant<'_>,
    ) -> Result<ReadRetention<'r, 'p>> {
        if let Err(e) = self.recheck_read_retained(expected, g) {
            self.root.poisoned = true;
            return Err(e);
        }
        Ok(ReadRetention {
            fence: Some(self),
            failed: AtomicBool::new(false),
        })
    }
}

/// Move-only local namespace retention, not a member drain or public
/// release proof. Does not expose reads, writes, or another Fence.
/// Unqualified abandonment fences the original root.
pub struct ReadRetention<'r, 'p> {
    fence: Option<Fence<'r, 'p>>,
    failed: AtomicBool,
}
impl ReadRetention<'_, '_> {
    pub fn recheck(&self, expected: RootWitness, g: &mut RequestGrant<'_>) -> Result<()> {
        let fence = self.fence.as_ref().ok_or_else(denied)?;
        if fence.root_witness() != expected {
            return Err(denied());
        }
        if self.failed.load(Ordering::Acquire) {
            return Err(unresolved());
        }
        let result = fence.recheck_read_retained(expected, g);
        if result.is_err() {
            // No later successful observation may launder an actual failed
            // check of this original retained namespace.
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    pub fn release_checked(
        mut self,
        expected: RootWitness,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        if self.failed.load(Ordering::Acquire) {
            return Err(unresolved());
        }
        self.fence
            .take()
            .ok_or_else(denied)?
            .release_read_checked(expected, g)
    }
}
impl Drop for ReadRetention<'_, '_> {
    fn drop(&mut self) {
        if let Some(fence) = &mut self.fence {
            fence.fence_unresolved();
        }
    }
}
/// A freshly created inert destination, not a FixtureRoot or writable open.
/// Original selected bytes remain borrowed and every actual member handle
/// remains retained until explicit local disposition.
pub struct LocalRestoreStage<'s, 'r, 'p, 'a> {
    source: &'s Fence<'r, 'p>,
    witness: RootWitness,
    source_parent: File,
    source_parent_id: FileId,
    path: &'s Path,
    directory: File,
    directory_id: FileId,
    parent: File,
    parent_id: FileId,
    lineage: AttemptLineage<'a>,
    expected_members: u64,
    members: ChargedBuffer<'a, Vec<StagedRestoreMember<'s>>>,
    failed: AtomicBool,
}
struct StagedRestoreMember<'s> {
    file: File,
    id: FileId,
    expected: &'s [u8],
}

fn stage_ancestors(path: &Path, source: FileId, g: &mut RequestGrant<'_>) -> Result<FileId> {
    if !path.is_absolute()
        || path.components().any(|c| {
            matches!(
                c,
                std::path::Component::ParentDir | std::path::Component::CurDir
            )
        })
    {
        return Err(denied());
    }
    let parent = path.parent().ok_or_else(denied)?;
    let mut first = None;
    for ancestor in parent.ancestors() {
        g.consume_work(units(ancestor.as_os_str().as_bytes().len())?)?;
        let meta = fs::symlink_metadata(ancestor).map_err(io)?;
        let id = FileId::from(&meta);
        if !meta.file_type().is_dir() || id == source {
            return Err(denied());
        }
        if first.is_none() {
            first = Some(id);
        }
    }
    first.ok_or_else(denied)
}

fn stage_name(index: u64) -> [u8; 27] {
    let mut name = *b"member-00000000000000000000";
    let mut value = index;
    for byte in name[7..].iter_mut().rev() {
        *byte = b'0' + (value % 10) as u8;
        value /= 10;
    }
    name
}

impl<'r, 'p> Fence<'r, 'p> {
    /// Create one new isolated copy namespace only. No historic archive name
    /// is used as a path; no existing path is adopted or overwritten.
    pub fn stage_fresh_destination<'s, 'a>(
        &'s self,
        path: &'s Path,
        expected_members: u64,
        lineage: AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<LocalRestoreStage<'s, 'r, 'p, 'a>> {
        if !lineage.matches_grant(g) || expected_members == 0 {
            return Err(denied());
        }
        let witness = self.root_witness();
        self.recheck_read_retained(witness, g)?;
        let source_parent_id = stage_ancestors(self.root.path, self.root.parents[0], g)?;
        let source_parent = check_dir(
            self.root.path.parent().ok_or_else(denied)?,
            source_parent_id,
        )?;
        let parent_id = stage_ancestors(path, self.root.parents[0], g)?;
        if parent_id.dev != self.root.parents[0].dev {
            return Err(denied());
        }
        let parent = check_dir(path.parent().ok_or_else(denied)?, parent_id)?;
        prove_absent(path)?;
        g.consume_work(units(path.as_os_str().as_bytes().len())?)?;
        let members = g.try_retained_vector(expected_members)?;
        let mut namespace_created = false;
        let created = (|| {
            let mut builder = DirBuilder::new();
            builder.mode(0o700);
            namespace_created = true;
            builder.create(path).map_err(io)?;
            let meta = fs::symlink_metadata(path).map_err(io)?;
            let directory_id = FileId::from(&meta);
            if directory_id == self.root.parents[0] || meta.mode() & 0o777 != 0o700 {
                return Err(denied());
            }
            let directory = check_dir(path, directory_id)?;
            lock(&directory)?;
            directory.sync_all().map_err(io)?;
            parent.sync_all().map_err(io)?;
            if stage_ancestors(path, self.root.parents[0], g)? != parent_id {
                return Err(denied());
            }
            check_dir(path, directory_id)?;
            if stage_ancestors(self.root.path, self.root.parents[0], g)? != source_parent_id {
                return Err(denied());
            }
            self.recheck_read_retained(witness, g)?;
            Ok((directory, directory_id))
        })();
        match created {
            Ok((directory, directory_id)) => Ok(LocalRestoreStage {
                source: self,
                witness,
                source_parent,
                source_parent_id,
                path,
                directory,
                directory_id,
                parent,
                parent_id,
                lineage,
                expected_members,
                members,
                failed: AtomicBool::new(false),
            }),
            Err(e) => {
                members.release_checked()?;
                Err(if namespace_created { unresolved() } else { e })
            }
        }
    }
}

impl<'s, 'r, 'p, 'a> LocalRestoreStage<'s, 'r, 'p, 'a> {
    fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if self.failed.load(Ordering::Acquire) || !self.lineage.matches_grant(g) {
            return Err(denied());
        }
        self.source.recheck_read_retained(self.witness, g)?;
        if stage_ancestors(self.source.root.path, self.source.root.parents[0], g)?
            != self.source_parent_id
            || FileId::from(&self.source_parent.metadata().map_err(io)?) != self.source_parent_id
            || stage_ancestors(self.path, self.source.root.parents[0], g)? != self.parent_id
            || FileId::from(&self.parent.metadata().map_err(io)?) != self.parent_id
            || FileId::from(&self.directory.metadata().map_err(io)?) != self.directory_id
        {
            return Err(denied());
        }
        let current = check_dir(self.path, self.directory_id)?;
        if current.metadata().map_err(io)?.mode() & 0o777 != 0o700 {
            return Err(denied());
        }
        Ok(())
    }
    fn check_member(
        &self,
        index: u64,
        member: &StagedRestoreMember<'_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let name = stage_name(index);
        let text = std::str::from_utf8(&name).map_err(|_| invalid())?;
        let n = units(member.expected.len())?;
        g.consume_work(n)?;
        path_call(self.path, Parent::Root, Some(text), g, |path, g| {
            let (current, id) = checked_file(path, false)?;
            if id != member.id
                || FileId::from(&member.file.metadata().map_err(io)?) != member.id
                || member.file.metadata().map_err(io)?.len() != n
                || current.metadata().map_err(io)?.len() != n
            {
                return Err(denied());
            }
            let mut offset = 0u64;
            let mut scratch = [0u8; 4096];
            for part in member.expected.chunks(scratch.len()) {
                g.consume_work(1)?;
                current
                    .read_exact_at(&mut scratch[..part.len()], offset)
                    .map_err(io)?;
                if &scratch[..part.len()] != part {
                    return Err(denied());
                }
                offset = offset
                    .checked_add(units(part.len())?)
                    .ok_or_else(overflow)?;
            }
            let (again, id) = checked_file(path, false)?;
            if id != member.id || again.metadata().map_err(io)?.len() != n {
                return Err(denied());
            }
            Ok(())
        })
    }
    pub fn write_member(
        &mut self,
        index: u64,
        expected: &'s [u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.lineage.matches_grant(g)
            || index != units(self.members.as_slice().len())?
            || index >= self.expected_members
        {
            return Err(denied());
        }
        let count = units(expected.len())?;
        g.check_input_bytes(count)?;
        let mut submitted = false;
        let result = (|| {
            self.recheck(g)?;
            let name = stage_name(index);
            let text = std::str::from_utf8(&name).map_err(|_| invalid())?;
            let member = path_call(self.path, Parent::Root, Some(text), g, |p, g| {
                prove_absent(p)?;
                submitted = true;
                let mut file = exclusive(p)?;
                write_all_checked(&mut file, expected, g)?;
                file.sync_all().map_err(io)?;
                let id = FileId::from(&file.metadata().map_err(io)?);
                Ok(StagedRestoreMember { file, id, expected })
            })?;
            self.directory.sync_all().map_err(io)?;
            self.parent.sync_all().map_err(io)?;
            self.check_member(index, &member, g)?;
            self.recheck(g)?;
            self.members
                .try_push_owned(member)
                .map_err(|_| overflow())?;
            Ok(())
        })();
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
        }
        if submitted && result.is_err() {
            Err(unresolved())
        } else {
            result
        }
    }
    /// Independent readback into a charged buffer. Same-length changed bytes,
    /// renamed/aliased paths and unexpected identities refuse before exposure.
    pub fn read_member(&mut self, index: u64, g: &mut RequestGrant<'a>) -> Result<ByteBuffer<'a>> {
        if !self.lineage.matches_grant(g) {
            return Err(denied());
        }
        let result = (|| {
            self.recheck(g)?;
            let member = self
                .members
                .as_slice()
                .get(usize::try_from(index).map_err(|_| overflow())?)
                .ok_or_else(denied)?;
            self.check_member(index, member, g)?;
            let n = units(member.expected.len())?;
            let mut out = ByteBuffer::allocate(g, n, true)?;
            let read = (|| {
                for _ in 0..n {
                    out.try_push(0)?;
                }
                g.consume_work(n)?;
                member
                    .file
                    .read_exact_at(out.as_mut_slice(), 0)
                    .map_err(io)?;
                if out.as_slice() != member.expected {
                    return Err(denied());
                }
                self.check_member(index, member, g)?;
                self.recheck(g)
            })();
            if let Err(e) = read {
                out.into_charged().release_checked()?;
                return Err(e);
            }
            Ok(out)
        })();
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    pub fn verify_complete(&mut self, g: &mut RequestGrant<'a>) -> Result<()> {
        self.check_complete(g)
    }
    fn check_complete(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.lineage.matches_grant(g) {
            return Err(denied());
        }
        let result = (|| {
            self.recheck(g)?;
            if units(self.members.as_slice().len())? != self.expected_members {
                return Err(denied());
            }
            let mut count = 0u64;
            for entry in fs::read_dir(self.path).map_err(io)? {
                g.consume_work(1)?;
                entry.map_err(io)?;
                count = count.checked_add(1).ok_or_else(overflow)?;
                if count > self.expected_members {
                    return Err(denied());
                }
            }
            if count != self.expected_members {
                return Err(denied());
            }
            for (index, member) in self.members.as_slice().iter().enumerate() {
                self.check_member(units(index)?, member, g)?;
            }
            self.recheck(g)
        })();
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    /// Capture actual fresh charged readbacks for every exact destination
    /// member. The move-only token borrows this stage until semantic replay
    /// disposes all views and performs checked final local verification.
    pub fn capture_readback<'v>(
        &'v mut self,
        g: &mut RequestGrant<'a>,
    ) -> Result<LocalRestoreReadback<'v, 's, 'r, 'p, 'a>> {
        self.verify_complete(g)?;
        let mut readbacks = g.try_retained_vector(self.expected_members)?;
        let result = (|| {
            for index in 0..self.expected_members {
                let member = self.read_member(index, g)?;
                if let Err(member) = readbacks.try_push_owned(member) {
                    member.into_charged().release_checked()?;
                    return Err(overflow());
                }
            }
            self.verify_complete(g)
        })();
        if let Err(e) = result {
            self.failed.store(true, Ordering::Release);
            settle_restore_readbacks(readbacks)?;
            return Err(e);
        }
        Ok(LocalRestoreReadback {
            stage: self,
            readbacks: Some(readbacks),
        })
    }
    /// Nonmatching original grant returns the exact still-held stage intact.
    /// A matching grant consumes the stage, whether verification succeeds or
    /// fails; the inner Result reports that actual terminal local disposition.
    #[allow(clippy::result_large_err)] // preserve original owner; no hidden heap box
    pub fn try_release_checked(
        self,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<Result<()>, Self> {
        if !self.lineage.matches_grant(g) {
            return Err(self);
        }
        Ok(self.release_original(g))
    }
    /// Known local disposal only; any incomplete or failed target remains
    /// inert on disk for inspection. Never delete, adopt, or promote it.
    /// Legacy consuming foreign refusal forfeits the original owner. It
    /// cannot successfully settle the original obligation: retain accounting
    /// unresolved, and let local handles fall out of scope without a checked
    /// unlock claim. Use try_release_checked for recoverable foreign refusal.
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        match self.try_release_checked(g) {
            Ok(result) => result,
            Err(mut original) => {
                original.members.retain_unresolved();
                Err(denied())
            }
        }
    }
    fn release_original(mut self, g: &mut RequestGrant<'a>) -> Result<()> {
        let result = self.verify_complete(g);
        let settlement = self.members.release_checked();
        let unlock = self.directory.unlock().map_err(io);
        result.and(settlement).and(unlock)
    }
}

fn settle_restore_readbacks(mut readbacks: ChargedBuffer<'_, Vec<ByteBuffer<'_>>>) -> Result<()> {
    let mut observed = Ok(());
    while let Some(member) = readbacks.swap_remove_owned(0) {
        observed = observed.and(member.into_charged().release_checked());
    }
    observed.and(readbacks.release_checked())
}

/// Concrete, immutable destination readbacks borrowed from one exact
/// stage. No raw buffer transfer, writable open or authority conversion.
/// Failure or abandonment prevents positive later stage verification.
/// A stage cannot be released while an actual readback is still borrowed.
/// ```compile_fail
/// use samueldb_platform::LocalRestoreStage;
/// use samueldb_resource::RequestGrant;
/// fn early<'s, 'r, 'p, 'a>(mut stage: LocalRestoreStage<'s, 'r, 'p, 'a>, g: &mut RequestGrant<'a>) {
///     let readback = stage.capture_readback(g).unwrap();
///     stage.release_checked(g).unwrap();
///     assert_eq!(readback.member_count(), 1);
/// }
/// ```
/// Borrowed member bytes cannot survive checked disposal.
/// ```compile_fail
/// use samueldb_platform::LocalRestoreReadback;
/// use samueldb_resource::RequestGrant;
/// fn early<'v, 's, 'r, 'p, 'a>(readback: LocalRestoreReadback<'v, 's, 'r, 'p, 'a>, g: &mut RequestGrant<'a>) {
///     let bytes = readback.member(0).unwrap();
///     readback.finish_checked(g).unwrap();
///     assert!(!bytes.is_empty());
/// }
/// ```
pub struct LocalRestoreReadback<'v, 's, 'r, 'p, 'a> {
    stage: &'v mut LocalRestoreStage<'s, 'r, 'p, 'a>,
    readbacks: Option<ChargedBuffer<'a, Vec<ByteBuffer<'a>>>>,
}
impl<'a> LocalRestoreReadback<'_, '_, '_, '_, 'a> {
    pub fn member_count(&self) -> u64 {
        self.stage.expected_members
    }
    pub fn member(&self, index: u64) -> Option<&[u8]> {
        self.readbacks
            .as_ref()?
            .as_slice()
            .get(usize::try_from(index).ok()?)
            .map(ByteBuffer::as_slice)
    }
    /// Independent full actual identity, namespace and byte observation while
    /// all original readback slices and the cooperative locks remain retained.
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        self.stage.check_complete(g)
    }
    /// Semantic owner must independently validate before this local disposal.
    /// No positive authority, application result or provider-wide drain.
    #[allow(clippy::result_large_err)] // return exact owner without boxing
    pub fn try_finish_checked(
        self,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<Result<()>, Self> {
        if !self.stage.lineage.matches_grant(g) {
            return Err(self);
        }
        Ok(self.finish_original(g))
    }
    pub fn finish_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        match self.try_finish_checked(g) {
            Ok(result) => result,
            Err(mut original) => {
                original.stage.failed.store(true, Ordering::Release);
                if let Some(mut readbacks) = original.readbacks.take() {
                    while let Some(member) = readbacks.swap_remove_owned(0) {
                        let mut charged = member.into_charged();
                        charged.retain_unresolved();
                    }
                    readbacks.retain_unresolved();
                }
                Err(denied())
            }
        }
    }
    fn finish_original(mut self, g: &mut RequestGrant<'a>) -> Result<()> {
        let result = self.recheck(g);
        let settle = settle_restore_readbacks(self.readbacks.take().ok_or_else(denied)?);
        let complete = result.and(settle);
        if complete.is_err() {
            self.stage.failed.store(true, Ordering::Release);
        }
        complete
    }
    /// Explicit known local cleanup on semantic verification refusal/cancel.
    /// Prevents later positive stage verification; no rollback or deletion.
    pub fn discard_checked(mut self) -> Result<()> {
        self.stage.failed.store(true, Ordering::Release);
        settle_restore_readbacks(self.readbacks.take().ok_or_else(denied)?)
    }
}
impl Drop for LocalRestoreReadback<'_, '_, '_, '_, '_> {
    fn drop(&mut self) {
        if self.readbacks.is_some() {
            self.stage.failed.store(true, Ordering::Release);
        }
    }
}
impl Drop for Fence<'_, '_> {
    fn drop(&mut self) {
        if self.pending_append.is_some() {
            self.root.poisoned = true;
        }
    }
}

fn write_all_checked(f: &mut File, bytes: &[u8], g: &mut RequestGrant<'_>) -> Result<()> {
    g.consume_work(units(bytes.len())?)?;
    let mut at = 0;
    while at < bytes.len() {
        g.consume_work(1)?;
        match f.write(&bytes[at..]) {
            Ok(0) => return Err(unresolved()),
            Ok(n) => at = at.checked_add(n).ok_or_else(overflow)?,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(io(e)),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use std::{
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(1);
    struct TestPath(PathBuf);
    impl TestPath {
        fn new() -> Self {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let mut root = std::env::temp_dir();
            root.push(format!(
                "samueldb-private-platform-{}-{n}",
                std::process::id()
            ));
            assert!(!root.exists());
            Self(root)
        }
    }
    impl Drop for TestPath {
        fn drop(&mut self) {
            if self.0.exists() {
                fs::remove_dir_all(&self.0).unwrap()
            }
        }
    }
    fn scope() -> FixtureScope {
        FixtureScope {
            provider: [1; 16],
            qualification_generation: 2,
            closed_private_parent: true,
            all_writers_cooperative: true,
            stable_mount: true,
        }
    }
    fn bounds() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 40000)
            .with(Dimension::RetainedBytes, 40000)
            .with(Dimension::InputBytes, 5000)
            .with(Dimension::OutputBytes, 5000)
            .with(Dimension::WorkUnits, 100000)
    }
    #[test]
    fn actual_lock_content_sync_directory_rename_and_exact_read() {
        let p = TestPath::new();
        let ledger = ResourceLedger::new(bounds());
        let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut r = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
        assert!(FixtureRoot::provision(&p.0, scope(), &mut g).is_err());
        let mut fence = r.acquire(&mut g).unwrap();
        let contender = OpenOptions::new()
            .read(true)
            .write(true)
            .open(p.0.join("lock"))
            .unwrap();
        assert!(matches!(
            contender.try_lock(),
            Err(TryLockError::WouldBlock)
        ));
        let stage = fence
            .prepare_replace(
                Name::immutable(Parent::Root, "slot-stage1").unwrap(),
                Slot::A,
                b"first",
                &mut g,
            )
            .unwrap();
        let first = fence.execute_replace(stage, &mut g).unwrap();
        assert!(
            fence
                .observe(&first, &mut g)
                .unwrap()
                .directory_sync_returned
        );
        assert!(!p.0.join("slot-stage1").exists());
        let ReadOutcome::Complete(bytes) = fence.read_slot(Slot::A, 1, 3, &mut g).unwrap() else {
            panic!("exact range")
        };
        assert_eq!(bytes.as_slice(), b"irs");
        bytes.into_charged().release_checked().unwrap();
        assert!(matches!(
            fence.read_slot(Slot::A, 3, 4, &mut g).unwrap(),
            ReadOutcome::ShortEof { observed: 2 }
        ));
        let immutable = Name::immutable(Parent::Data, "obj-abc-1").unwrap();
        let x = fence.create_immutable(immutable, b"data", &mut g).unwrap();
        assert_eq!(x.content_length(), 4);
        assert!(fence.observe(&x, &mut g).is_ok());
        assert!(fence
            .create_immutable(immutable, b"overwrite", &mut g)
            .is_err());
        let replacement = fence
            .prepare_replace(
                Name::immutable(Parent::Root, "slot-stage2").unwrap(),
                Slot::A,
                b"second",
                &mut g,
            )
            .unwrap();
        let second = fence.execute_replace(replacement, &mut g).unwrap();
        assert!(fence.observe(&first, &mut g).is_err());
        assert!(fence.observe(&second, &mut g).is_ok());
        drop(fence);
        contender.try_lock().unwrap();
        contender.unlock().unwrap();
        let mut next = r.acquire(&mut g).unwrap();
        assert!(next.observe(&second, &mut g).is_err());
        assert_eq!(next.generation(), 2);
        let ReadOutcome::Complete(bytes) = next.read_slot(Slot::A, 0, 6, &mut g).unwrap() else {
            panic!("exact")
        };
        assert_eq!(bytes.as_slice(), b"second");
        bytes.into_charged().release_checked().unwrap();
        drop(next);
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn retired_wal_rechecks_actual_bytes_and_never_reopens_handle() {
        let p = TestPath::new();
        let ledger = ResourceLedger::new(bounds());
        let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut r = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
        let mut f = r.acquire(&mut g).unwrap();
        let n = Name::immutable(Parent::Wal, "retire-me").unwrap();
        let wal = f.create_active_wal(n, b"head", &mut g).unwrap();
        let AppendProgress::Complete(prefix) = f.append_wal(&wal, 4, b"tail", &mut g).unwrap()
        else {
            panic!("exact append")
        };
        f.barrier_append(&wal, prefix, &mut g).unwrap();
        let retired = f.retire_wal(wal, b"headtail", &mut g).unwrap();
        assert_eq!(retired.bytes(), b"headtail");
        retired.recheck(&f, &mut g).unwrap();
        assert!(f.create_active_wal(n, b"replacement", &mut g).is_err());
        f.recheck_absent_slot(Slot::B, &mut g).unwrap();
        let staged = f
            .prepare_replace(
                Name::immutable(Parent::Root, "new-slot").unwrap(),
                Slot::B,
                b"new",
                &mut g,
            )
            .unwrap();
        f.execute_replace(staged, &mut g).unwrap();
        assert!(f.recheck_absent_slot(Slot::B, &mut g).is_err());
        // Deliberate out-of-band same-length corruption in a disposable test
        // fixture is a refusal, not a supported external-writer workflow.
        fs::write(p.0.join("wal").join("retire-me"), b"headfail").unwrap();
        assert!(retired.recheck(&f, &mut g).is_err());
        drop(f);
        let f = r.acquire(&mut g).unwrap();
        assert!(retired.recheck(&f, &mut g).is_err());
        retired.release_checked().unwrap();
        drop(f);
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn queued_old_fence_never_executes_and_missing_parent_barrier_fences() {
        let p = TestPath::new();
        let ledger = ResourceLedger::new(bounds());
        let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut r = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
        let mut f = r.acquire(&mut g).unwrap();
        let staged = f
            .prepare_replace(
                Name::immutable(Parent::Root, "stage-old").unwrap(),
                Slot::B,
                b"old",
                &mut g,
            )
            .unwrap();
        drop(f);
        let mut f = r.acquire(&mut g).unwrap();
        assert!(f.execute_replace(staged, &mut g).is_err());
        assert!(!p.0.join("stage-old").exists());
        assert!(!p.0.join("CURRENT.B").exists());
        let staged = f
            .prepare_replace(
                Name::immutable(Parent::Root, "stage-new").unwrap(),
                Slot::B,
                b"new",
                &mut g,
            )
            .unwrap();
        assert!(f.replace_inner(staged, &mut g, true).is_err());
        assert_eq!(fs::read(p.0.join("CURRENT.B")).unwrap(), b"new");
        assert!(f.read_slot(Slot::B, 0, 3, &mut g).is_err());
        drop(f);
        assert!(r.acquire(&mut g).is_err());
        g.release_checked().unwrap();
    }
    #[test]
    fn exact_append_and_barrier_then_ambiguous_confirmed_prefix() {
        let p = TestPath::new();
        let ledger = ResourceLedger::new(bounds());
        let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
        let mut fence = root.acquire(&mut g).unwrap();
        let name = Name::immutable(Parent::Wal, "log-test").unwrap();
        let wal = fence
            .create_active_wal(name, b"1234567890", &mut g)
            .unwrap();
        assert!(matches!(
            fence.append_wal(&wal, 9, b"ignored", &mut g).unwrap(),
            AppendProgress::NoSubmission
        ));
        let AppendProgress::Complete(a) = fence.append_wal(&wal, 10, b"abc", &mut g).unwrap()
        else {
            panic!("append")
        };
        let fact = fence.barrier_append(&wal, a, &mut g).unwrap();
        assert_eq!((fact.offset(), fact.end()), (10, 13));
        assert!(fence.check_append_barrier(&wal, &fact));
        let unknown = fence
            .append_inner(&wal, 13, b"abcdefgh", &mut g, Some(3))
            .unwrap();
        assert!(matches!(
            unknown,
            AppendProgress::Unknown { confirmed_end: 16 }
        ));
        assert!(!fence.check_append_barrier(&wal, &fact));
        assert!(fence.append_wal(&wal, 21, b"x", &mut g).is_err());
        assert_eq!(
            fs::read(p.0.join("wal/log-test")).unwrap(),
            b"1234567890abcabc"
        );
        drop(fence);
        assert!(root.acquire(&mut g).is_err());
        g.release_checked().unwrap();
    }
    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    fn selected_process_cut_rejects_invalid_prefix_before_submission() {
        let p = TestPath::new();
        let ledger = ResourceLedger::new(bounds());
        let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
        let mut fence = root.acquire(&mut g).unwrap();
        let name = Name::immutable(Parent::Wal, "process-cut").unwrap();
        let wal = fence.create_active_wal(name, b"header", &mut g).unwrap();
        for cutoff in [0, 4, 5] {
            assert!(fence
                .append_wal_interrupted_fixture(&wal, 6, b"abcd", cutoff, &mut g)
                .is_err());
            assert!(fence.owns_wal(&wal));
            assert_eq!(fs::read(p.0.join("wal/process-cut")).unwrap(), b"header");
        }
        assert!(matches!(
            fence
                .append_wal_interrupted_fixture(&wal, 6, b"abcd", 2, &mut g)
                .unwrap(),
            AppendProgress::Unknown { confirmed_end: 8 }
        ));
        assert_eq!(fs::read(p.0.join("wal/process-cut")).unwrap(), b"headerab");
        assert!(!fence.owns_wal(&wal));
        drop(fence);
        assert!(root.acquire(&mut g).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn exact_original_prefix_and_reacquired_member_are_distinct() {
        let p = TestPath::new();
        let ledger = ResourceLedger::new(bounds());
        let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
        let mut fence = root.acquire(&mut g).unwrap();
        let name = Name::immutable(Parent::Wal, "log-test").unwrap();
        let wal = fence.create_active_wal(name, b"1234", &mut g).unwrap();
        assert!(fence.check_wal_prefix(&wal, b"1234", &mut g).is_ok());
        assert!(fence.check_wal_prefix(&wal, b"1235", &mut g).is_err());
        assert!(fence.check_wal_prefix(&wal, b"123", &mut g).is_err());
        let AppendProgress::Complete(a) = fence.append_wal(&wal, 4, b"5678", &mut g).unwrap()
        else {
            panic!("append")
        };
        let fact = fence.barrier_append(&wal, a, &mut g).unwrap();
        assert!(fence.check_append_barrier(&wal, &fact));
        assert!(fence.check_wal_prefix(&wal, b"12345678", &mut g).is_ok());
        assert!(fence.check_append_barrier(&wal, &fact)); // no sequence advance
        let old = fence.inspect_existing(name, &mut g).unwrap().unwrap();
        assert_eq!(old.bytes(), b"12345678");
        assert!(fence.recheck_existing(&old, &mut g).is_ok());
        drop(wal);
        drop(fence);
        let mut next = root.acquire(&mut g).unwrap();
        assert!(next.recheck_existing(&old, &mut g).is_err());
        let fresh = next.inspect_existing(name, &mut g).unwrap().unwrap();
        assert_eq!(fresh.bytes(), old.bytes());
        assert!(next.recheck_existing(&fresh, &mut g).is_ok());
        assert!(next
            .inspect_existing(Name::immutable(Parent::Wal, "missing").unwrap(), &mut g)
            .unwrap()
            .is_none());
        old.release_checked().unwrap();
        fresh.release_checked().unwrap();
        drop(next);
        g.release_checked().unwrap();
    }
    #[test]
    fn closed_namespace_required_and_symlink_alias_refused() {
        let p = TestPath::new();
        let ledger = ResourceLedger::new(bounds());
        let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
        assert!(FixtureRoot::provision(
            &p.0,
            FixtureScope {
                closed_private_parent: false,
                ..scope()
            },
            &mut g
        )
        .is_err());
        assert!(!p.0.exists());
        let mut r = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
        assert!(Name::immutable(Parent::Root, "../escape").is_err());
        assert!(Name::immutable(Parent::Root, "LOCK").is_err());
        assert!(Name::immutable(Parent::Root, "lock").is_err());
        let mut f = r.acquire(&mut g).unwrap();
        assert!(f
            .prepare_replace(
                Name::immutable(Parent::Wal, "stage-wrong").unwrap(),
                Slot::A,
                b"x",
                &mut g
            )
            .is_err());
        let target = Name::immutable(Parent::Data, "target").unwrap();
        let _ = f.create_immutable(target, b"x", &mut g).unwrap();
        std::os::unix::fs::symlink("target", p.0.join("data/alias")).unwrap();
        assert!(f
            .read_range(
                Name::immutable(Parent::Data, "alias").unwrap(),
                0,
                1,
                &mut g
            )
            .is_err());
        drop(f);
        g.release_checked().unwrap();
    }
    #[test]
    fn existing_member_recheck_refuses_foreign_ledger() {
        let p = TestPath::new();
        let owner = ResourceLedger::new(bounds());
        let foreign = ResourceLedger::new(bounds());
        let mut g = owner.admit(Estimate::known(bounds())).unwrap();
        let mut other = foreign.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
        let mut fence = root.acquire(&mut g).unwrap();
        let name = Name::immutable(Parent::Data, "original-member").unwrap();
        fence.create_immutable(name, b"retained", &mut g).unwrap();
        let member = fence.inspect_existing(name, &mut g).unwrap().unwrap();
        let before = other.held();
        assert!(fence.recheck_existing(&member, &mut other).is_err());
        assert_eq!(other.held(), before);
        fence.recheck_existing(&member, &mut g).unwrap();
        member.release_checked().unwrap();
        drop(fence);
        other.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn completed_append_without_barrier_cannot_escape_fence() {
        let p = TestPath::new();
        let ledger = ResourceLedger::new(bounds());
        let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
        let mut fence = root.acquire(&mut g).unwrap();
        let name = Name::immutable(Parent::Wal, "pending-wal").unwrap();
        let wal = fence.create_active_wal(name, b"head", &mut g).unwrap();
        let AppendProgress::Complete(append) = fence.append_wal(&wal, 4, b"tail", &mut g).unwrap()
        else {
            panic!("complete append")
        };
        assert!(fence.inspect_existing(name, &mut g).is_err());
        assert!(fence.append_wal(&wal, 8, b"wrong", &mut g).is_err());
        // Abandon the exact unbarriered completed append. The physical bytes
        // persist as an uncertain prefix; no new root fence may be acquired.
        let _abandoned = append;
        drop(fence);
        assert_eq!(fs::read(p.0.join("wal/pending-wal")).unwrap(), b"headtail");
        assert!(root.acquire(&mut g).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn terminal_local_read_release_unlocks_exact_original_and_refuses_successor() {
        let p = TestPath::new();
        let ledger = ResourceLedger::new(bounds());
        let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
        let mut fence = root.acquire(&mut g).unwrap();
        let witness = fence.root_witness();
        let name = Name::immutable(Parent::Data, "drained-member").unwrap();
        fence.create_immutable(name, b"exact", &mut g).unwrap();
        let member = fence.inspect_existing(name, &mut g).unwrap().unwrap();
        fence.recheck_existing(&member, &mut g).unwrap();
        member.release_checked().unwrap();
        let contender = OpenOptions::new()
            .read(true)
            .write(true)
            .open(p.0.join("lock"))
            .unwrap();
        assert!(matches!(
            contender.try_lock(),
            Err(TryLockError::WouldBlock)
        ));
        fence.release_read_checked(witness, &mut g).unwrap();
        contender.try_lock().unwrap();
        contender.unlock().unwrap();
        let next = root.acquire(&mut g).unwrap();
        assert!(next.release_read_checked(witness, &mut g).is_err());
        assert!(root.acquire(&mut g).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn terminal_read_release_checks_all_parent_names_and_pending_append() {
        for mode in 0..3 {
            let p = TestPath::new();
            let ledger = ResourceLedger::new(bounds());
            let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
            let mut fence = root.acquire(&mut g).unwrap();
            let witness = fence.root_witness();
            match mode {
                0 => {
                    // Exact retained root/lock unchanged, but one different
                    // parent. No clean release based on root name alone.
                    fs::rename(p.0.join("data"), p.0.join("old-data")).unwrap();
                    fs::create_dir(p.0.join("data")).unwrap();
                }
                1 => {
                    let wal = fence
                        .create_active_wal(
                            Name::immutable(Parent::Wal, "pending").unwrap(),
                            b"head",
                            &mut g,
                        )
                        .unwrap();
                    let AppendProgress::Complete(_append) =
                        fence.append_wal(&wal, 4, b"tail", &mut g).unwrap()
                    else {
                        panic!("completed prefix")
                    };
                }
                _ => {
                    let _pending = fence
                        .prepare_replace(
                            Name::immutable(Parent::Root, "queued").unwrap(),
                            Slot::B,
                            b"private",
                            &mut g,
                        )
                        .unwrap();
                }
            }
            assert!(fence.release_read_checked(witness, &mut g).is_err());
            assert!(root.acquire(&mut g).is_err());
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn retained_read_lock_excludes_contender_until_explicit_terminal_release() {
        let p = TestPath::new();
        let ledger = ResourceLedger::new(bounds());
        let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
        let mut fence = root.acquire(&mut g).unwrap();
        let witness = fence.root_witness();
        let name = Name::immutable(Parent::Data, "held-member").unwrap();
        fence.create_immutable(name, b"exact", &mut g).unwrap();
        let member = fence.inspect_existing(name, &mut g).unwrap().unwrap();
        fence.recheck_existing(&member, &mut g).unwrap();
        member.release_checked().unwrap();
        let retention = fence.retain_read_checked(witness, &mut g).unwrap();
        let contender = OpenOptions::new()
            .read(true)
            .write(true)
            .open(p.0.join("lock"))
            .unwrap();
        assert!(matches!(
            contender.try_lock(),
            Err(TryLockError::WouldBlock)
        ));
        let mut foreign = witness;
        foreign.fence += 1;
        assert!(retention.recheck(foreign, &mut g).is_err());
        retention.recheck(witness, &mut g).unwrap();
        assert!(matches!(
            contender.try_lock(),
            Err(TryLockError::WouldBlock)
        ));
        retention.release_checked(witness, &mut g).unwrap();
        contender.try_lock().unwrap();
        contender.unlock().unwrap();
        let next = root.acquire(&mut g).unwrap();
        assert!(next.retain_read_checked(witness, &mut g).is_err());
        assert!(root.acquire(&mut g).is_err());
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn retained_read_refuses_pending_changed_namespace_and_abandonment() {
        for mode in 0..5 {
            let p = TestPath::new();
            let ledger = ResourceLedger::new(bounds());
            let mut g = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&p.0, scope(), &mut g).unwrap();
            let mut fence = root.acquire(&mut g).unwrap();
            let witness = fence.root_witness();
            if mode == 0 {
                let wal = fence
                    .create_active_wal(
                        Name::immutable(Parent::Wal, "held-pending").unwrap(),
                        b"head",
                        &mut g,
                    )
                    .unwrap();
                let AppendProgress::Complete(_append) =
                    fence.append_wal(&wal, 4, b"tail", &mut g).unwrap()
                else {
                    panic!("complete append")
                };
                assert!(fence.retain_read_checked(witness, &mut g).is_err());
            } else if mode == 1 {
                let _pending = fence
                    .prepare_replace(
                        Name::immutable(Parent::Root, "held-queued").unwrap(),
                        Slot::B,
                        b"exact",
                        &mut g,
                    )
                    .unwrap();
                assert!(fence.retain_read_checked(witness, &mut g).is_err());
            } else {
                let retention = fence.retain_read_checked(witness, &mut g).unwrap();
                if mode == 2 {
                    // Same root and lock, changed original parent.
                    fs::rename(p.0.join("wal"), p.0.join("old-wal")).unwrap();
                    fs::create_dir(p.0.join("wal")).unwrap();
                    assert!(retention.recheck(witness, &mut g).is_err());
                    fs::remove_dir(p.0.join("wal")).unwrap();
                    fs::rename(p.0.join("old-wal"), p.0.join("wal")).unwrap();
                    assert!(retention.recheck(witness, &mut g).is_err());
                    assert!(retention.release_checked(witness, &mut g).is_err());
                } else if mode == 3 {
                    // Same parent, replaced lock anchor.
                    fs::rename(p.0.join("lock"), p.0.join("old-lock")).unwrap();
                    File::create(p.0.join("lock")).unwrap();
                    assert!(retention.recheck(witness, &mut g).is_err());
                    assert!(retention.release_checked(witness, &mut g).is_err());
                } else {
                    drop(retention);
                }
            }
            assert!(root.acquire(&mut g).is_err());
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn fresh_restore_stage_excludes_source_and_existing_and_checks_exact_copy() {
        let src = TestPath::new();
        let dest = TestPath::new();
        let other = TestPath::new();
        fs::create_dir(&other.0).unwrap();
        let ledger = ResourceLedger::new(bounds());
        let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
        let mut fence = root.acquire(&mut owner).unwrap();
        let name = Name::immutable(Parent::Data, "source").unwrap();
        fence
            .create_immutable(name, b"original", &mut owner)
            .unwrap();
        let witness = fence.root_witness();
        let remaining = owner.held();
        let (mut g, lineage) = owner.split_attempt(remaining).unwrap();
        assert!(fence
            .stage_fresh_destination(&src.0, 2, lineage, &mut g)
            .is_err());
        let nested = src.0.join("inside");
        assert!(fence
            .stage_fresh_destination(&nested, 2, lineage, &mut g)
            .is_err());
        assert!(!nested.exists());
        assert!(fence
            .stage_fresh_destination(&other.0, 2, lineage, &mut g)
            .is_err());
        let mut stage = fence
            .stage_fresh_destination(&dest.0, 2, lineage, &mut g)
            .unwrap();
        let contender = File::open(&dest.0).unwrap();
        assert!(matches!(
            contender.try_lock(),
            Err(TryLockError::WouldBlock)
        ));
        assert!(stage.write_member(1, b"wrong order", &mut g).is_err());
        stage.write_member(0, b"exact original", &mut g).unwrap();
        assert!(stage.write_member(0, b"overwrite", &mut g).is_err());
        stage.write_member(1, b"original 2", &mut g).unwrap();
        stage.verify_complete(&mut g).unwrap();
        let read = stage.read_member(0, &mut g).unwrap();
        assert_eq!(read.as_slice(), b"exact original");
        read.into_charged().release_checked().unwrap();
        let read = stage.read_member(1, &mut g).unwrap();
        assert_eq!(read.as_slice(), b"original 2");
        read.into_charged().release_checked().unwrap();
        stage.release_checked(&mut g).unwrap();
        contender.try_lock().unwrap();
        contender.unlock().unwrap();
        assert_eq!(fs::read(src.0.join("data/source")).unwrap(), b"original");
        assert_eq!(
            fs::read(dest.0.join("member-00000000000000000000")).unwrap(),
            b"exact original"
        );
        assert!(!dest.0.join("CURRENT.A").exists());
        assert!(fence
            .stage_fresh_destination(&dest.0, 2, lineage, &mut g)
            .is_err());
        fence.release_read_checked(witness, &mut g).unwrap();
        g.release_checked().unwrap();
        owner.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn fresh_restore_stage_refuses_missing_extra_mutated_replaced_and_foreign() {
        for mode in 0..6 {
            let src = TestPath::new();
            let dest = TestPath::new();
            let ledger = ResourceLedger::new(bounds());
            let foreign_ledger = ResourceLedger::new(bounds());
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let fence = root.acquire(&mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let mut stage = fence
                .stage_fresh_destination(&dest.0, 2, lineage, &mut g)
                .unwrap();
            stage.write_member(0, b"exact", &mut g).unwrap();
            let member_path = dest.0.join("member-00000000000000000000");
            if mode == 0 {
                assert!(stage.verify_complete(&mut g).is_err());
            } else {
                stage.write_member(1, b"other", &mut g).unwrap();
                match mode {
                    1 => {
                        fs::write(&member_path, b"wrong").unwrap();
                        assert!(stage.read_member(0, &mut g).is_err());
                    }
                    2 => {
                        let moved = dest.0.join("moved");
                        fs::rename(&member_path, &moved).unwrap();
                        fs::write(&member_path, b"exact").unwrap();
                        assert!(stage.read_member(0, &mut g).is_err());
                    }
                    3 => {
                        fs::write(dest.0.join("extra"), b"other").unwrap();
                        assert!(stage.verify_complete(&mut g).is_err());
                    }
                    4 => {
                        let mut foreign = foreign_ledger.admit(Estimate::known(bounds())).unwrap();
                        assert!(stage.read_member(0, &mut foreign).is_err());
                        foreign.release_checked().unwrap();
                        stage.verify_complete(&mut g).unwrap();
                    }
                    _ => {
                        fs::rename(src.0.join("data"), src.0.join("old-data")).unwrap();
                        fs::create_dir(src.0.join("data")).unwrap();
                        assert!(stage.verify_complete(&mut g).is_err());
                    }
                }
            }
            if mode == 4 {
                stage.release_checked(&mut g).unwrap();
            } else {
                assert!(stage.release_checked(&mut g).is_err());
            }
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn fresh_restore_stage_refuses_target_parent_replacement_symlink_and_hardlink() {
        for mode in 0..3 {
            let src = TestPath::new();
            let outer = TestPath::new();
            fs::create_dir(&outer.0).unwrap();
            let parent = outer.0.join("private-parent");
            fs::create_dir(&parent).unwrap();
            let moved_parent = outer.0.join("old-parent");
            let dest = parent.join("staging");
            let ledger = ResourceLedger::new(bounds());
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let fence = root.acquire(&mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            if mode == 0 {
                let alias = outer.0.join("alias");
                std::os::unix::fs::symlink(&parent, &alias).unwrap();
                assert!(fence
                    .stage_fresh_destination(&alias.join("staging"), 1, lineage, &mut g)
                    .is_err());
                assert!(!dest.exists());
            } else {
                let mut stage = fence
                    .stage_fresh_destination(&dest, 1, lineage, &mut g)
                    .unwrap();
                stage.write_member(0, b"exact", &mut g).unwrap();
                if mode == 1 {
                    fs::rename(&parent, &moved_parent).unwrap();
                    fs::create_dir(&parent).unwrap();
                    fs::rename(moved_parent.join("staging"), &dest).unwrap();
                    // Destination inode unchanged; original parent differs.
                } else {
                    fs::hard_link(
                        dest.join("member-00000000000000000000"),
                        outer.0.join("extra-link"),
                    )
                    .unwrap();
                }
                assert!(stage.verify_complete(&mut g).is_err());
                assert!(stage.release_checked(&mut g).is_err());
                assert!(dest.exists());
                assert_eq!(
                    fs::read(dest.join("member-00000000000000000000")).unwrap(),
                    b"exact"
                );
            }
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn fresh_restore_stage_refuses_replaced_source_containing_parent() {
        let outer = TestPath::new();
        let dest = TestPath::new();
        fs::create_dir(&outer.0).unwrap();
        let parent = outer.0.join("source-parent");
        fs::create_dir(&parent).unwrap();
        let moved_parent = outer.0.join("former-parent");
        let source = parent.join("store");
        let ledger = ResourceLedger::new(bounds());
        let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(&source, scope(), &mut owner).unwrap();
        let fence = root.acquire(&mut owner).unwrap();
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let mut stage = fence
            .stage_fresh_destination(&dest.0, 1, lineage, &mut g)
            .unwrap();
        stage.write_member(0, b"exact", &mut g).unwrap();
        fs::rename(&parent, &moved_parent).unwrap();
        fs::create_dir(&parent).unwrap();
        fs::rename(moved_parent.join("store"), &source).unwrap();
        // The source root itself and original lock are unchanged.
        assert!(fence
            .recheck_read_retained(fence.root_witness(), &mut g)
            .is_ok());
        assert!(stage.verify_complete(&mut g).is_err());
        assert!(stage.release_checked(&mut g).is_err());
        drop(fence);
        g.release_checked().unwrap();
        owner.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn fresh_restore_stage_preserves_failed_real_member_submission() {
        let expected = [b'x'; 1000];
        let mut partial_or_unbarriered = false;
        for work in (300..5000).step_by(100) {
            let src = TestPath::new();
            let dest = TestPath::new();
            let ledger = ResourceLedger::new(bounds());
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let fence = root.acquire(&mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let mut stage = fence
                .stage_fresh_destination(&dest.0, 1, lineage, &mut g)
                .unwrap();
            let mut limited = g
                .split(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, 2000)
                        .with(Dimension::RetainedBytes, 2000)
                        .with(Dimension::InputBytes, 1000)
                        .with(Dimension::WorkUnits, work),
                )
                .unwrap();
            let result = stage.write_member(0, &expected, &mut limited);
            limited.release_checked().unwrap();
            if result.is_ok() {
                stage.release_checked(&mut g).unwrap();
            } else {
                let member = dest.0.join("member-00000000000000000000");
                if member.exists() {
                    partial_or_unbarriered = true;
                    let before = fs::read(&member).unwrap();
                    assert!(expected.starts_with(&before));
                    assert!(stage.write_member(0, b"retry", &mut g).is_err());
                    assert!(stage.release_checked(&mut g).is_err());
                    assert_eq!(fs::read(member).unwrap(), before);
                } else {
                    assert!(stage.release_checked(&mut g).is_err());
                }
            }
            drop(fence);
            assert!(dest.0.exists());
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
        assert!(partial_or_unbarriered);
    }

    #[test]
    fn restore_readback_holds_both_actual_locks_and_all_exact_member_views() {
        let src = TestPath::new();
        let dest = TestPath::new();
        let ledger = ResourceLedger::new(bounds());
        let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
        let fence = root.acquire(&mut owner).unwrap();
        let witness = fence.root_witness();
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let mut stage = fence
            .stage_fresh_destination(&dest.0, 2, lineage, &mut g)
            .unwrap();
        stage.write_member(0, b"first", &mut g).unwrap();
        stage.write_member(1, b"second", &mut g).unwrap();
        let source_contender = OpenOptions::new()
            .read(true)
            .write(true)
            .open(src.0.join("lock"))
            .unwrap();
        let destination_contender = File::open(&dest.0).unwrap();
        for _ in 0..2 {
            let readback = stage.capture_readback(&mut g).unwrap();
            assert_eq!(readback.member_count(), 2);
            let first = readback.member(0).unwrap();
            let second = readback.member(1).unwrap();
            assert!(readback.member(2).is_none());
            assert_eq!(first, b"first");
            assert_eq!(second, b"second");
            readback.recheck(&mut g).unwrap();
            assert_eq!(first, b"first");
            assert_eq!(second, b"second");
            assert!(matches!(
                source_contender.try_lock(),
                Err(TryLockError::WouldBlock)
            ));
            assert!(matches!(
                destination_contender.try_lock(),
                Err(TryLockError::WouldBlock)
            ));
            readback.finish_checked(&mut g).unwrap();
        }
        stage.release_checked(&mut g).unwrap();
        destination_contender.try_lock().unwrap();
        destination_contender.unlock().unwrap();
        assert!(matches!(
            source_contender.try_lock(),
            Err(TryLockError::WouldBlock)
        ));
        fence.release_read_checked(witness, &mut g).unwrap();
        source_contender.try_lock().unwrap();
        source_contender.unlock().unwrap();
        g.release_checked().unwrap();
        owner.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn restore_readback_detects_replay_time_changes_and_refuses_unchecked_disposition() {
        for mode in 0..5 {
            let src = TestPath::new();
            let dest = TestPath::new();
            let renamed = TestPath::new();
            let ledger = ResourceLedger::new(bounds());
            let foreign_ledger = ResourceLedger::new(bounds());
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let fence = root.acquire(&mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let mut stage = fence
                .stage_fresh_destination(&dest.0, 1, lineage, &mut g)
                .unwrap();
            stage.write_member(0, b"exact", &mut g).unwrap();
            let readback = stage.capture_readback(&mut g).unwrap();
            let member_path = dest.0.join("member-00000000000000000000");
            match mode {
                0 => {
                    fs::write(&member_path, b"wrong").unwrap();
                    assert_eq!(readback.member(0), Some(b"exact".as_slice()));
                    assert!(readback.recheck(&mut g).is_err());
                    fs::write(&member_path, b"exact").unwrap();
                    assert!(readback.recheck(&mut g).is_err());
                    assert!(readback.finish_checked(&mut g).is_err());
                }
                1 => {
                    fs::rename(&dest.0, &renamed.0).unwrap();
                    fs::create_dir(&dest.0).unwrap();
                    fs::write(&member_path, b"exact").unwrap();
                    assert!(readback.recheck(&mut g).is_err());
                    assert!(readback.finish_checked(&mut g).is_err());
                }
                2 => {
                    readback.discard_checked().unwrap();
                }
                3 => {
                    drop(readback);
                }
                _ => {
                    let mut foreign = foreign_ledger.admit(Estimate::known(bounds())).unwrap();
                    assert!(readback.recheck(&mut foreign).is_err());
                    foreign.release_checked().unwrap();
                    readback.recheck(&mut g).unwrap();
                    readback.finish_checked(&mut g).unwrap();
                }
            }
            if mode == 4 {
                stage.release_checked(&mut g).unwrap();
            } else {
                assert!(stage.release_checked(&mut g).is_err());
            }
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn restore_readback_and_stage_foreign_disposition_preserves_original_token_or_fences() {
        for mode in 0..3 {
            let src = TestPath::new();
            let dest = TestPath::new();
            let ledger = ResourceLedger::new(bounds());
            let foreign_ledger = ResourceLedger::new(bounds());
            let mut foreign = foreign_ledger.admit(Estimate::known(bounds())).unwrap();
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let fence = root.acquire(&mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let mut stage = fence
                .stage_fresh_destination(&dest.0, 1, lineage, &mut g)
                .unwrap();
            stage.write_member(0, b"exact", &mut g).unwrap();
            let contender = File::open(&dest.0).unwrap();
            if mode == 0 {
                let readback = stage.capture_readback(&mut g).unwrap();
                let readback = match readback.try_finish_checked(&mut foreign) {
                    Err(original) => original,
                    Ok(_) => panic!("foreign consumed exact readback"),
                };
                assert_eq!(readback.member(0), Some(b"exact".as_slice()));
                assert!(matches!(
                    contender.try_lock(),
                    Err(TryLockError::WouldBlock)
                ));
                readback.finish_checked(&mut g).unwrap();
                let stage = match stage.try_release_checked(&mut foreign) {
                    Err(original) => original,
                    Ok(_) => panic!("foreign consumed exact stage"),
                };
                assert!(matches!(
                    contender.try_lock(),
                    Err(TryLockError::WouldBlock)
                ));
                stage.release_checked(&mut g).unwrap();
                g.release_checked().unwrap();
                owner.release_checked().unwrap();
                assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            } else {
                if mode == 1 {
                    assert!(stage.release_checked(&mut foreign).is_err());
                } else {
                    let readback = stage.capture_readback(&mut g).unwrap();
                    assert!(readback.finish_checked(&mut foreign).is_err());
                    assert!(stage.release_checked(&mut g).is_err());
                }
                assert!(ledger.snapshot().is_err());
                assert!(ledger.admit(Estimate::known(Quantities::ZERO)).is_err());
                let _ = g.release_checked();
                let _ = owner.release_checked();
            }
            contender.try_lock().unwrap();
            contender.unlock().unwrap();
            foreign.release_checked().unwrap();
            assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
            assert_eq!(
                fs::read(dest.0.join("member-00000000000000000000")).unwrap(),
                b"exact"
            );
        }
    }

    #[test]
    fn restore_readback_refused_capture_settles_partial_member_buffers() {
        let first = [b'a'; 256];
        let second = [b'b'; 512];
        let mut saw_refusal = false;
        let mut saw_success = false;
        for work in (1000..18500).step_by(500) {
            let src = TestPath::new();
            let dest = TestPath::new();
            let ledger = ResourceLedger::new(bounds());
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let fence = root.acquire(&mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let mut stage = fence
                .stage_fresh_destination(&dest.0, 2, lineage, &mut g)
                .unwrap();
            stage.write_member(0, &first, &mut g).unwrap();
            stage.write_member(1, &second, &mut g).unwrap();
            let mut limited = g
                .split(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, 5000)
                        .with(Dimension::RetainedBytes, 5000)
                        .with(
                            Dimension::OutputBytes,
                            if work == 18000 { 256 } else { 1000 },
                        )
                        .with(Dimension::WorkUnits, work),
                )
                .unwrap();
            match stage.capture_readback(&mut limited) {
                Ok(readback) => {
                    assert_ne!(work, 18000);
                    saw_success = true;
                    assert_eq!(readback.member(0), Some(first.as_slice()));
                    assert_eq!(readback.member(1), Some(second.as_slice()));
                    readback.finish_checked(&mut g).unwrap();
                }
                Err(_) => saw_refusal = true,
            }
            limited.release_checked().unwrap();
            let _ = stage.release_checked(&mut g);
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
        assert!(saw_refusal && saw_success);
    }
    #[test]
    fn checked_read_refusals_settle_owned_buffers() {
        // Fresh exact root for each work limit: no retry of a fenced source.
        for work in [140, 220, 310, 400, 490, 650, 850, 1200] {
            for inspect in [false, true] {
                let p = TestPath::new();
                let owner_ledger = ResourceLedger::new(bounds());
                let mut owner = owner_ledger.admit(Estimate::known(bounds())).unwrap();
                let mut root = FixtureRoot::provision(&p.0, scope(), &mut owner).unwrap();
                let name = Name::immutable(Parent::Data, "member-quota").unwrap();
                let mut f = root.acquire(&mut owner).unwrap();
                f.create_immutable(name, b"retained bytes", &mut owner)
                    .unwrap();
                let q = bounds().with(Dimension::WorkUnits, work);
                let small = ResourceLedger::new(q);
                let mut g = small.admit(Estimate::known(q)).unwrap();
                if inspect {
                    if let Ok(Some(member)) = f.inspect_existing(name, &mut g) {
                        member.release_checked().unwrap();
                    }
                } else if let Ok(ReadOutcome::Complete(bytes)) = f.read_range(name, 0, 14, &mut g) {
                    bytes.into_charged().release_checked().unwrap();
                }
                drop(f);
                g.release_checked().unwrap();
                owner.release_checked().unwrap();
                assert_eq!(small.snapshot().unwrap().held(), Quantities::ZERO);
                assert_eq!(owner_ledger.snapshot().unwrap().held(), Quantities::ZERO);
            }
        }
    }
}
