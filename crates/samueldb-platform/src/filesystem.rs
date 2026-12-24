//! Safe synchronous private filesystem mechanics fixtures.
//! No storage provider or power-loss durability qualification is issued.
use crate::ByteBuffer;
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{AttemptLineage, ChargedBuffer, RequestGrant};
use std::{
    cell::OnceCell,
    fs::{self, DirBuilder, File, Metadata, OpenOptions, TryLockError},
    io::{ErrorKind, Read, Seek, SeekFrom, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{DirBuilderExt, FileExt, MetadataExt, OpenOptionsExt, PermissionsExt},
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
        self.acquire_observation(false, g)
    }
    /// Acquire the same original captured anchor exclusively for private
    /// read-only observation. An old shared reader or writer refuses Busy.
    /// No I/O writer or fresh Fence can be constructed from this inspection.
    pub fn acquire_exclusive_observation<'c>(
        &'c self,
        g: &mut RequestGrant<'_>,
    ) -> Result<FixtureReadInspection<'c, 'r, 'p>> {
        self.acquire_observation(true, g)
    }
    fn acquire_observation<'c>(
        &'c self,
        exclusive: bool,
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
                    let acquired = if exclusive {
                        lock.try_lock()
                    } else {
                        lock.try_lock_shared()
                    };
                    match acquired {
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
            exclusive,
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
/// Selected process-only retained shared or exclusive read-only inspection. No conversion into
/// a FixtureRoot, Fence, RootWitness, existing synchronized member, or
/// production provider.
/// ```compile_fail
/// use samueldb_platform::{FixtureReadInspection, Fence};
/// fn cannot_write<'c,'r,'p>(r: FixtureReadInspection<'c,'r,'p>) -> Fence<'r,'p> { r }
/// ```
#[cfg(feature = "d1c-process-crash-verify")]
pub struct FixtureReadInspection<'c, 'r, 'p> {
    captured: &'c CapturedFixtureRead<'r, 'p>,
    lock: File,
    exclusive: bool,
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
/// Borrowed exact inputs to privately qualify an exclusive observation.
/// All present targets must correspond to the supplied members in target
/// roster order. These fields themselves confer no authority.
#[cfg(feature = "d1c-process-crash-verify")]
pub struct FixtureAppendEvidence<'s, 'c, 'r, 'p, 'a> {
    pub targets: &'s [&'s FixtureReadTarget<'c, 'r, 'p, 'a>],
    pub members: &'s [&'s FixtureReadMember<'c, 'r, 'p, 'a>],
    pub original: &'s FixtureReadTarget<'c, 'r, 'p, 'a>,
    pub prior: WalWitness,
    pub actual: &'s FixtureReadMember<'c, 'r, 'p, 'a>,
    pub exact: &'s [u8],
}
#[cfg(feature = "d1c-process-crash-verify")]
struct FixtureAppendBinding<'a> {
    target_name: samueldb_resource::BufferCustody<'a>,
    member: Option<(
        samueldb_resource::BufferCustody<'a>,
        samueldb_resource::BufferCustody<'a>,
    )>,
}
/// Move-only private exclusive read-only append *candidate custody*. This is
/// an inert prerequisite, never a writer, provider or append/receipt authority.
/// ```compile_fail
/// use samueldb_platform::{FixtureAppendCustody, Fence};
/// fn no_writer<'c,'r,'p,'a>(c: FixtureAppendCustody<'c,'r,'p,'a>) -> Fence<'r,'p> { c }
/// ```
#[cfg(feature = "d1c-process-crash-verify")]
pub struct FixtureAppendCustody<'c, 'r, 'p, 'a> {
    inspection: FixtureReadInspection<'c, 'r, 'p>,
    bindings: ChargedBuffer<'a, Vec<FixtureAppendBinding<'a>>>,
    prior: WalWitness,
    wal_target: usize,
    failed: AtomicBool,
}
#[cfg(feature = "d1c-process-crash-verify")]
impl<'c, 'r, 'p, 'a> FixtureAppendCustody<'c, 'r, 'p, 'a> {
    fn check_bindings(
        &self,
        evidence: &FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.bindings.same_ledger(g) || self.failed.load(Ordering::Acquire) {
            return Err(denied());
        }
        if evidence.prior != self.prior
            || evidence.targets.len() != self.bindings.as_slice().len()
            || !evidence
                .targets
                .get(self.wal_target)
                .is_some_and(|target| core::ptr::eq(*target, evidence.original))
        {
            return Err(denied());
        }
        let mut members = evidence.members.iter().copied();
        for (target, binding) in evidence.targets.iter().zip(self.bindings.as_slice()) {
            g.consume_work(1)?;
            if !target.name.matches_original_custody(binding.target_name) {
                return Err(denied());
            }
            if let Some((name, bytes)) = binding.member {
                let member = members.next().ok_or_else(denied)?;
                if !member.name.matches_original_custody(name)
                    || !member.bytes.matches_original_custody(bytes)
                {
                    return Err(denied());
                }
                if core::ptr::eq(*target, evidence.original)
                    && !core::ptr::eq(member, evidence.actual)
                {
                    return Err(denied());
                }
            }
        }
        if members.next().is_some() {
            return Err(denied());
        }
        let n = units(evidence.exact.len())?;
        g.check_input_bytes(n)?;
        g.consume_work(n)?;
        if evidence.actual.bytes() != evidence.exact {
            return Err(denied());
        }
        Ok(())
    }
    pub fn recheck(
        &self,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.bindings.same_ledger(g) || self.failed.load(Ordering::Acquire) {
            return Err(denied());
        }
        let result = self.check_bindings(&evidence, g).and_then(|()| {
            self.inspection
                .validate_private_append(&evidence, g)
                .map(|_| ())
        });
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    /// Adopt only the exact original existing active WAL inode under the
    /// continuously retained original exclusive lock. No write or new fence.
    #[cfg(feature = "private-staging-dispatch-fixture")]
    #[allow(clippy::result_large_err)] // retain the exact original owner on refusal without allocation
    pub fn adopt_private_writable(
        self,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<FixturePrivateWritableCustody<'c, 'r, 'p, 'a>, (Self, G1vError)> {
        if !self.bindings.same_ledger(g) {
            return Err((self, denied()));
        }
        let adopted = (|| {
            self.check_bindings(&evidence, g)?;
            self.inspection.validate_private_append(&evidence, g)?;
            let length = units(evidence.exact.len())?;
            let name = evidence.original.name()?;
            let descriptor = self.inspection.member_path(name, g, |path, _| {
                // checked_file uses read/write only, never create/truncate/append.
                let (fd, id) = checked_file(path, true)?;
                if id != self.prior.file {
                    return Err(denied());
                }
                Ok(fd)
            })?;
            self.check_image(&descriptor, &evidence, &[], length, g)?;
            Ok((descriptor, length))
        })();
        match adopted {
            Ok((file, length)) => Ok(FixturePrivateWritableCustody {
                original: self,
                file,
                length,
            }),
            Err(e) => {
                self.failed.store(true, Ordering::Release);
                Err((self, e))
            }
        }
    }
    #[cfg(feature = "private-staging-dispatch-fixture")]
    fn check_image(
        &self,
        writable: &File,
        evidence: &FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        suffix: &[u8],
        extent: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_bindings(evidence, g)?;
        let inspection = &self.inspection;
        inspection.recheck_exact_captured_roster(evidence.targets, g)?;
        inspection.matches_prior_wal(evidence.original, self.prior, g)?;
        for member in evidence.members {
            if !core::ptr::eq(*member, evidence.actual) {
                inspection.recheck(member, g)?;
            }
        }
        let length = units(evidence.exact.len())?
            .checked_add(units(suffix.len())?)
            .ok_or_else(overflow)?;
        if extent != length {
            return Err(denied());
        }
        inspection.member_path(evidence.original.name()?, g, |path, g| {
            let (reader, id) = inspection.member_file(path)?;
            if id != self.prior.file {
                return Err(denied());
            }
            for fd in [writable, &evidence.actual.file, &reader] {
                let meta = fd.metadata().map_err(io)?;
                if FileId::from(&meta) != id
                    || meta.nlink() != 1
                    || meta.uid() != inspection.captured.parent.uid
                    || meta.mode() & 0o777 != 0o600
                    || meta.len() != extent
                {
                    return Err(denied());
                }
                g.consume_work(extent)?;
                let mut offset = 0u64;
                let mut scratch = [0u8; 4096];
                for expected in [evidence.exact, suffix] {
                    for part in expected.chunks(scratch.len()) {
                        g.consume_work(1)?;
                        fd.read_exact_at(&mut scratch[..part.len()], offset)
                            .map_err(io)?;
                        if &scratch[..part.len()] != part {
                            return Err(denied());
                        }
                        offset = offset
                            .checked_add(units(part.len())?)
                            .ok_or_else(overflow)?;
                    }
                }
                let after = fd.metadata().map_err(io)?;
                if FileId::from(&after) != id || after.len() != extent || after.nlink() != 1 {
                    return Err(denied());
                }
            }
            let (again, current) = inspection.member_file(path)?;
            if current != id || again.metadata().map_err(io)?.len() != extent {
                return Err(denied());
            }
            Ok(())
        })?;
        inspection.recheck_exact_captured_roster(evidence.targets, g)?;
        inspection.matches_prior_wal(evidence.original, self.prior, g)
    }
    /// Owner must already settle dependent captured targets/readback. No
    /// checked terminal success on a failed or foreign binding.
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        let Self {
            inspection,
            mut bindings,
            failed,
            ..
        } = self;
        let matching = bindings.same_ledger(g);
        let settlement = if matching {
            bindings.release_checked()
        } else {
            bindings.retain_unresolved();
            Err(denied())
        };
        let validation = if failed.load(Ordering::Acquire) {
            Err(unresolved())
        } else {
            Ok(())
        };
        settlement
            .and(validation)
            .and(inspection.release_read_checked(g))
    }
}

/// Separate provider-only writable custody of the exact original WAL inode.
/// No ordinary Fence/ActiveWal/raw File, generic IO or writer admission.
/// ```compile_fail
/// use samueldb_platform::{FixturePrivateWritableCustody,Fence};
/// fn no_writer<'c,'r,'p,'a>(w:FixturePrivateWritableCustody<'c,'r,'p,'a>)->Fence<'r,'p>{w}
/// ```
#[cfg(feature = "private-staging-dispatch-fixture")]
pub struct FixturePrivateWritableCustody<'c, 'r, 'p, 'a> {
    original: FixtureAppendCustody<'c, 'r, 'p, 'a>,
    file: File,
    length: u64,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'c, 'r, 'p, 'a> FixturePrivateWritableCustody<'c, 'r, 'p, 'a> {
    pub fn recheck(
        &self,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.original.bindings.same_ledger(g) || self.original.failed.load(Ordering::Acquire) {
            return Err(denied());
        }
        let result = self
            .original
            .check_image(&self.file, &evidence, &[], self.length, g);
        if result.is_err() {
            self.original.failed.store(true, Ordering::Release);
        }
        result
    }
    /// Prepare exactly one selected suffix, consuming this distinct private
    /// physical owner. Native/Core independently qualify the supplied fresh
    /// runtime/claim/dispatch coordinates and canonical operation.
    #[allow(clippy::result_large_err)] // preserve exact original owner without allocation on refusal
    pub fn prepare_append(
        self,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        selection: FixturePrivateAppendSelection,
        suffix: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<FixturePrivateWalAppend<'c, 'r, 'p, 'a>, (Self, G1vError)> {
        if !selection.valid()
            || selection.expected_offset != self.length
            || suffix.is_empty()
            || !self.original.bindings.same_ledger(g)
        {
            return Err((self, denied()));
        }
        let prepared = (|| {
            let n = units(suffix.len())?;
            let end = self.length.checked_add(n).ok_or_else(overflow)?;
            g.check_input_bytes(n)?;
            self.original
                .check_image(&self.file, &evidence, &[], self.length, g)?;
            let mut bytes = ByteBuffer::allocate(g, n, false)?;
            let result = (|| {
                g.consume_work(n)?;
                bytes.try_extend_from_slice(suffix)?;
                self.original
                    .check_image(&self.file, &evidence, &[], self.length, g)
            })();
            if let Err(e) = result {
                bytes.into_charged().release_checked()?;
                return Err(e);
            }
            Ok((bytes, end))
        })();
        match prepared {
            Ok((suffix, end)) => Ok(FixturePrivateWalAppend {
                writer: self,
                selection,
                suffix,
                end,
                state: FixturePrivateAppendState::Prepared,
                #[cfg(feature = "private-staging-row-recovery-fixture")]
                postimage_custody: None,
                #[cfg(feature = "private-staging-row-recovery-fixture")]
                retirement_captured: false,
            }),
            Err(e) => {
                self.original.failed.store(true, Ordering::Release);
                Err((self, e))
            }
        }
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        let Self { original, file, .. } = self;
        drop(file);
        original.release_checked(g)
    }
}

/// Opaque selected fresh private dispatch coordinates. The independent
/// Native/Core/Registry owners validate their semantic authority; Platform
/// binds the exact coordinates to the single physical effect scope.
#[cfg(feature = "private-staging-dispatch-fixture")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixturePrivateAppendSelection {
    pub store: [u8; 16],
    pub runtime_incarnation: u64,
    pub provider: [u8; 32],
    pub qualification_generation: u64,
    pub runtime_fence: u64,
    pub dispatch_sequence: u64,
    pub request_digest: [u8; 32],
    pub expected_offset: u64,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl FixturePrivateAppendSelection {
    fn valid(self) -> bool {
        self.store != [0; 16]
            && self.runtime_incarnation != 0
            && self.provider != [0; 32]
            && self.qualification_generation != 0
            && self.runtime_fence != 0
            && self.dispatch_sequence != 0
    }
}
#[cfg(feature = "private-staging-dispatch-fixture")]
#[derive(PartialEq, Eq)]
enum FixturePrivateAppendState {
    Prepared,
    Refused,
    Possible,
    Written,
    Barriered,
    ReadbackVerified,
    Unknown,
}
/// Single exact non-overlapping selected physical suffix scope. Opaque
/// coordinates and bytes do not authorize semantic dispatch. No ordinary
/// Fence, generic write/offset, writable descriptor or second operation.
/// ```compile_fail
/// use samueldb_platform::{FixturePrivateWalAppend,Fence};
/// fn no_writer<'c,'r,'p,'a>(w:FixturePrivateWalAppend<'c,'r,'p,'a>)->Fence<'r,'p>{w}
/// ```
#[cfg(feature = "private-staging-dispatch-fixture")]
pub struct FixturePrivateWalAppend<'c, 'r, 'p, 'a> {
    writer: FixturePrivateWritableCustody<'c, 'r, 'p, 'a>,
    selection: FixturePrivateAppendSelection,
    suffix: ByteBuffer<'a>,
    end: u64,
    state: FixturePrivateAppendState,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    postimage_custody: Option<samueldb_resource::BufferCustody<'a>>,
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    retirement_captured: bool,
}
#[cfg(feature = "private-staging-dispatch-fixture")]
impl<'c, 'r, 'p, 'a> FixturePrivateWalAppend<'c, 'r, 'p, 'a> {
    fn binding(
        &self,
        selection: FixturePrivateAppendSelection,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        if selection != self.selection
            || !self.suffix.same_ledger(g)
            || self.writer.original.failed.load(Ordering::Acquire)
        {
            return Err(denied());
        }
        Ok(())
    }
    /// Whether this physical scope has reached any possible effect. An
    /// independent owner uses this distinction without inferring commit.
    pub fn possible_submission(&self) -> bool {
        !matches!(
            self.state,
            FixturePrivateAppendState::Prepared | FixturePrivateAppendState::Refused
        )
    }
    fn latch_unknown(&mut self) {
        self.state = FixturePrivateAppendState::Unknown;
        self.writer.original.failed.store(true, Ordering::Release);
    }
    pub fn append_once(
        &mut self,
        selection: FixturePrivateAppendSelection,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.append_inner(
            selection,
            evidence,
            g,
            #[cfg(test)]
            None,
        )
    }
    fn append_inner(
        &mut self,
        selection: FixturePrivateAppendSelection,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
        #[cfg(test)] interrupt: Option<usize>,
    ) -> Result<()> {
        self.binding(selection, g)?;
        if self.state != FixturePrivateAppendState::Prepared {
            return Err(denied());
        }
        // Pre-effect checked byte/work admission; no possible write yet.
        let length = units(self.suffix.len())?;
        g.check_input_bytes(length)?;
        g.consume_work(length)?;
        if let Err(e) = self.writer.original.check_image(
            &self.writer.file,
            &evidence,
            &[],
            self.writer.length,
            g,
        ) {
            self.state = FixturePrivateAppendState::Refused;
            self.writer.original.failed.store(true, Ordering::Release);
            return Err(e);
        }
        #[cfg(test)]
        if interrupt.is_some_and(|at| at == 0 || at >= self.suffix.len()) {
            return Err(denied());
        }
        self.state = FixturePrivateAppendState::Possible;
        let result = (|| {
            let mut at = 0usize;
            while at < self.suffix.len() {
                g.consume_work(1)?;
                let offset = self
                    .writer
                    .length
                    .checked_add(units(at)?)
                    .ok_or_else(overflow)?;
                #[cfg(test)]
                let limit = interrupt.unwrap_or(self.suffix.len());
                #[cfg(not(test))]
                let limit = self.suffix.len();
                #[cfg(test)]
                if at >= limit {
                    return Err(unresolved());
                }
                let written = self
                    .writer
                    .file
                    .write_at(&self.suffix.as_slice()[at..limit], offset)
                    .map_err(io)?;
                if written == 0 {
                    return Err(unresolved());
                }
                at = at.checked_add(written).ok_or_else(overflow)?;
            }
            self.writer.original.check_image(
                &self.writer.file,
                &evidence,
                self.suffix.as_slice(),
                self.end,
                g,
            )
        })();
        if result.is_err() {
            self.latch_unknown();
            return Err(unresolved());
        }
        self.state = FixturePrivateAppendState::Written;
        Ok(())
    }
    /// Separate actual same-FD file synchronization and exact full-image
    /// verification. Not a physical power-loss or semantic commit receipt.
    pub fn barrier(
        &mut self,
        selection: FixturePrivateAppendSelection,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.binding(selection, g)?;
        if self.state != FixturePrivateAppendState::Written {
            return Err(denied());
        }
        let result = (|| {
            self.writer.original.check_image(
                &self.writer.file,
                &evidence,
                self.suffix.as_slice(),
                self.end,
                g,
            )?;
            self.writer.file.sync_all().map_err(io)?;
            self.writer.original.check_image(
                &self.writer.file,
                &evidence,
                self.suffix.as_slice(),
                self.end,
                g,
            )
        })();
        if result.is_err() {
            self.latch_unknown();
            return Err(unresolved());
        }
        self.state = FixturePrivateAppendState::Barriered;
        Ok(())
    }
    /// Fresh actual complete physical bytes for independent Native/Recovery
    /// semantic verification. Not a generated expected image.
    pub fn readback(
        &mut self,
        selection: FixturePrivateAppendSelection,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ByteBuffer<'a>> {
        self.binding(selection, g)?;
        if self.state != FixturePrivateAppendState::Barriered {
            return Err(denied());
        }
        if let Err(e) = g.check_input_bytes(self.end) {
            self.latch_unknown();
            return Err(e);
        }
        let mut output = match ByteBuffer::allocate(g, self.end, false) {
            Ok(v) => v,
            Err(e) => {
                self.latch_unknown();
                return Err(e);
            }
        };
        let result = (|| {
            self.writer.original.check_image(
                &self.writer.file,
                &evidence,
                self.suffix.as_slice(),
                self.end,
                g,
            )?;
            for _ in 0..self.end {
                output.try_push(0)?;
            }
            g.consume_work(self.end)?;
            self.writer.original.inspection.member_path(
                evidence.original.name()?,
                g,
                |path, _| {
                    let (reader, id) = self.writer.original.inspection.member_file(path)?;
                    if id != self.writer.original.prior.file
                        || reader.metadata().map_err(io)?.len() != self.end
                    {
                        return Err(denied());
                    }
                    reader.read_exact_at(output.as_mut_slice(), 0).map_err(io)
                },
            )?;
            let prefix = evidence.exact.len();
            if output.as_slice().get(..prefix) != Some(evidence.exact)
                || output.as_slice().get(prefix..) != Some(self.suffix.as_slice())
            {
                return Err(denied());
            }
            self.writer.original.check_image(
                &self.writer.file,
                &evidence,
                self.suffix.as_slice(),
                self.end,
                g,
            )
        })();
        if result.is_err() {
            self.latch_unknown();
            output.into_charged().release_checked()?;
            return Err(unresolved());
        }
        self.state = FixturePrivateAppendState::ReadbackVerified;
        #[cfg(feature = "private-staging-row-recovery-fixture")]
        {
            self.postimage_custody = Some(output.original_custody());
        }
        Ok(output)
    }
    /// Recheck the exact physical postimage under the same retained original
    /// lock after independent owner semantic replay. No additional effect or
    /// semantic phase/commit authority follows.
    pub fn recheck_confirmed(
        &mut self,
        selection: FixturePrivateAppendSelection,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.binding(selection, g)?;
        if self.state != FixturePrivateAppendState::ReadbackVerified {
            return Err(denied());
        }
        let result = self.writer.original.check_image(
            &self.writer.file,
            &evidence,
            self.suffix.as_slice(),
            self.end,
            g,
        );
        if result.is_err() {
            self.latch_unknown();
            return Err(unresolved());
        }
        Ok(())
    }
    /// Exact independently returned postimage backing, after Native typed
    /// replay, not a newly equivalent generated/re-read buffer.
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    pub fn recheck_confirmed_image(
        &mut self,
        selection: FixturePrivateAppendSelection,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        actual: &ByteBuffer<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.binding(selection, g)?;
        if self.state != FixturePrivateAppendState::ReadbackVerified || self.retirement_captured {
            return Err(denied());
        }
        let result = (|| {
            let custody = self.postimage_custody.ok_or_else(denied)?;
            if !actual.matches_original_custody(custody) || units(actual.len())? != self.end {
                return Err(denied());
            }
            g.check_input_bytes(self.end)?;
            g.consume_work(self.end)?;
            let split = evidence.exact.len();
            if actual.as_slice().get(..split) != Some(evidence.exact)
                || actual.as_slice().get(split..) != Some(self.suffix.as_slice())
            {
                return Err(denied());
            }
            self.recheck_confirmed(selection, evidence, g)
        })();
        if result.is_err() {
            self.latch_unknown();
        }
        result
    }
    /// Capture a separate independent inert original postappend physical
    /// witness; retain original actual returned image, exact original roster
    /// descriptors and independently read immutable non-WAL member bytes.
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    #[allow(clippy::result_large_err)] // return exact original charged owner on refusal
    pub fn retain_post_append_witness(
        &mut self,
        selection: FixturePrivateAppendSelection,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        actual: ByteBuffer<'a>,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<
        FixturePrivatePostAppendWitness<'c, 'r, 'p, 'a>,
        (ByteBuffer<'a>, G1vError),
    > {
        if let Err(e) = self.recheck_confirmed_image(
            selection,
            FixtureAppendEvidence {
                targets: evidence.targets,
                members: evidence.members,
                original: evidence.original,
                prior: evidence.prior,
                actual: evidence.actual,
                exact: evidence.exact,
            },
            &actual,
            g,
        ) {
            return Err((actual, e));
        }
        let count = match units(evidence.targets.len()) {
            Ok(n) => n,
            Err(e) => {
                self.latch_unknown();
                return Err((actual, e));
            }
        };
        let mut entries = match g.try_retained_vector(count) {
            Ok(v) => v,
            Err(e) => {
                self.latch_unknown();
                return Err((actual, e));
            }
        };
        let inspection = &self.writer.original.inspection;
        let result = (|| {
            let mut members = evidence.members.iter().copied();
            for (index, original) in evidence.targets.iter().enumerate() {
                let length = units(original.name.len())?;
                g.check_input_bytes(length)?;
                g.consume_work(length)?;
                let mut name = ByteBuffer::allocate(g, length, false)?;
                if let Err(e) = name.try_extend_from_slice(original.name.as_slice()) {
                    name.into_charged().release_checked()?;
                    return Err(e);
                }
                let held = match original
                    .original
                    .as_ref()
                    .map(|(file, id)| file.try_clone().map(|file| (file, *id)))
                    .transpose()
                {
                    Ok(value) => value,
                    Err(e) => {
                        name.into_charged().release_checked()?;
                        return Err(io(e));
                    }
                };
                let target = FixtureReadTarget {
                    captured: original.captured,
                    parent: original.parent,
                    name,
                    original: held,
                };
                let immutable = if target.present() {
                    let old = match members.next() {
                        Some(v) => v,
                        None => {
                            target.release_checked()?;
                            return Err(denied());
                        }
                    };
                    if index == self.writer.original.wal_target {
                        None
                    } else {
                        match inspection.read_captured(&target, g) {
                            Ok(Some(member)) if member.bytes() == old.bytes() => Some(member),
                            Ok(value) => {
                                let cleanup =
                                    value.map_or(Ok(()), FixtureReadMember::release_checked);
                                cleanup.and(target.release_checked())?;
                                return Err(denied());
                            }
                            Err(e) => {
                                target.release_checked()?;
                                return Err(e);
                            }
                        }
                    }
                } else {
                    None
                };
                let entry = FixturePostAppendEntry { target, immutable };
                if let Err(entry) = entries.try_push_owned(entry) {
                    let result = entry.release_checked();
                    result?;
                    return Err(overflow());
                }
            }
            if members.next().is_some() {
                return Err(denied());
            }
            self.writer.original.check_image(
                &self.writer.file,
                &evidence,
                self.suffix.as_slice(),
                self.end,
                g,
            )
        })();
        if let Err(e) = result {
            self.latch_unknown();
            let cleanup = settle_post_append_entries(entries);
            return Err((actual, cleanup.err().unwrap_or(e)));
        }
        let witness = FixturePrivatePostAppendWitness {
            captured: inspection.captured,
            entries,
            postimage: actual,
            selection,
            prior: self.writer.original.prior,
            wal_index: self.writer.original.wal_target,
            extent: self.end,
            failed: AtomicBool::new(false),
            retired: AtomicBool::new(false),
        };
        if let Err(e) = witness.check_under(inspection, g) {
            self.latch_unknown();
            let FixturePrivatePostAppendWitness {
                entries, postimage, ..
            } = witness;
            let cleanup = settle_post_append_entries(entries);
            return Err((postimage, cleanup.err().unwrap_or(e)));
        }
        self.retirement_captured = true;
        Ok(witness)
    }
    /// Checked old stage release after dependent disposal and exact original
    /// generated witness. No fresh acquisition or semantic retirement follows
    /// from OS unlock alone.
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    pub fn release_retired_checked(
        mut self,
        witness: &FixturePrivatePostAppendWitness<'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let result = (|| {
            self.binding(witness.selection, g)?;
            if self.state != FixturePrivateAppendState::ReadbackVerified
                || !self.retirement_captured
                || witness.prior != self.writer.original.prior
                || witness.extent != self.end
                || !witness
                    .postimage
                    .matches_original_custody(self.postimage_custody.ok_or_else(denied)?)
            {
                return Err(denied());
            }
            witness.check_under(&self.writer.original.inspection, g)?;
            witness.check_file(&self.writer.file, g)
        })();
        if result.is_err() {
            self.latch_unknown();
            witness.failed.store(true, Ordering::Release);
        }
        self.retirement_captured = false;
        let release = self.release_checked(g);
        let completed = result.and(release);
        if completed.is_ok() {
            witness.retired.store(true, Ordering::Release);
        } else {
            witness.failed.store(true, Ordering::Release);
        }
        completed
    }
    /// Explicit unresolved disposition after a dependent owner cleanup
    /// failure. Never qualify physical retirement even if actual unlock
    /// and known local backing disposal succeed.
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    pub fn release_unresolved_checked(mut self, g: &mut RequestGrant<'a>) -> Result<()> {
        self.latch_unknown();
        self.release_checked(g)
    }
    /// Owner settles original readbacks and returned full image before
    /// consuming disposition. Unknown/possible/unbarriered effects never
    /// qualify checked success, even if OS unlock succeeds.
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        #[cfg(feature = "private-staging-row-recovery-fixture")]
        let retired_without_witness = self.retirement_captured;
        #[cfg(not(feature = "private-staging-row-recovery-fixture"))]
        let retired_without_witness = false;
        let Self {
            writer,
            suffix,
            state,
            ..
        } = self;
        let matching = suffix.same_ledger(g);
        let mut backing = suffix.into_charged();
        let settlement = if matching {
            backing.release_checked()
        } else {
            backing.retain_unresolved();
            Err(denied())
        };
        let status = if !retired_without_witness
            && matches!(
                state,
                FixturePrivateAppendState::Prepared | FixturePrivateAppendState::ReadbackVerified
            ) {
            Ok(())
        } else {
            Err(unresolved())
        };
        settlement.and(status).and(writer.release_checked(g))
    }
}

#[cfg(feature = "private-staging-row-recovery-fixture")]
struct FixturePostAppendEntry<'c, 'r, 'p, 'a> {
    target: FixtureReadTarget<'c, 'r, 'p, 'a>,
    immutable: Option<FixtureReadMember<'c, 'r, 'p, 'a>>,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl FixturePostAppendEntry<'_, '_, '_, '_> {
    fn release_checked(self) -> Result<()> {
        let result = self
            .immutable
            .map_or(Ok(()), FixtureReadMember::release_checked);
        result.and(self.target.release_checked())
    }
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
fn settle_post_append_entries(
    mut entries: ChargedBuffer<'_, Vec<FixturePostAppendEntry<'_, '_, '_, '_>>>,
) -> Result<()> {
    let mut result = Ok(());
    while let Some(entry) = entries.swap_remove_owned(0) {
        result = result.and(entry.release_checked());
    }
    result.and(entries.release_checked())
}
/// Independently retained exact actual postappend image and complete original
/// roster custody. No exclusive lock/writer is retained by this witness.
/// ```compile_fail
/// use samueldb_platform::{FixturePrivatePostAppendWitness,FixturePrivateWritableCustody};
/// fn no_writer<'c,'r,'p,'a>(w:FixturePrivatePostAppendWitness<'c,'r,'p,'a>)->FixturePrivateWritableCustody<'c,'r,'p,'a>{w}
/// ```
#[cfg(feature = "private-staging-row-recovery-fixture")]
pub struct FixturePrivatePostAppendWitness<'c, 'r, 'p, 'a> {
    captured: &'c CapturedFixtureRead<'r, 'p>,
    entries: ChargedBuffer<'a, Vec<FixturePostAppendEntry<'c, 'r, 'p, 'a>>>,
    postimage: ByteBuffer<'a>,
    selection: FixturePrivateAppendSelection,
    prior: WalWitness,
    wal_index: usize,
    extent: u64,
    failed: AtomicBool,
    retired: AtomicBool,
}
#[cfg(feature = "private-staging-row-recovery-fixture")]
impl<'c, 'r, 'p, 'a> FixturePrivatePostAppendWitness<'c, 'r, 'p, 'a> {
    pub fn bytes(&self) -> &[u8] {
        self.postimage.as_slice()
    }
    pub fn extent(&self) -> u64 {
        self.extent
    }
    pub fn selection(&self) -> FixturePrivateAppendSelection {
        self.selection
    }
    pub fn prior_wal(&self) -> WalWitness {
        self.prior
    }
    fn check_file(&self, file: &File, g: &mut RequestGrant<'a>) -> Result<()> {
        self.check_file_image(file, &[], g)
    }
    fn check_file_image(&self, file: &File, suffix: &[u8], g: &mut RequestGrant<'a>) -> Result<()> {
        let extent = self
            .extent
            .checked_add(units(suffix.len())?)
            .ok_or_else(overflow)?;
        let meta = file.metadata().map_err(io)?;
        if FileId::from(&meta) != self.prior.file
            || meta.len() != extent
            || meta.nlink() != 1
            || meta.uid() != self.captured.parent.uid
            || meta.mode() & 0o777 != 0o600
        {
            return Err(denied());
        }
        g.check_input_bytes(extent)?;
        g.consume_work(extent)?;
        let mut scratch = [0u8; 4096];
        let mut offset = 0u64;
        for part in self
            .postimage
            .as_slice()
            .chunks(scratch.len())
            .chain(suffix.chunks(scratch.len()))
        {
            g.consume_work(1)?;
            file.read_exact_at(&mut scratch[..part.len()], offset)
                .map_err(io)?;
            if &scratch[..part.len()] != part {
                return Err(denied());
            }
            offset = offset
                .checked_add(units(part.len())?)
                .ok_or_else(overflow)?;
        }
        let after = file.metadata().map_err(io)?;
        if FileId::from(&after) != self.prior.file || after.len() != extent || after.nlink() != 1 {
            return Err(denied());
        }
        Ok(())
    }
    fn check_under(
        &self,
        inspection: &FixtureReadInspection<'c, 'r, 'p>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.check_under_image(inspection, &[], g)
    }
    fn check_under_image(
        &self,
        inspection: &FixtureReadInspection<'c, 'r, 'p>,
        suffix: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.entries.same_ledger(g)
            || !self.postimage.same_ledger(g)
            || self.failed.load(Ordering::Acquire)
            || !inspection.is_exclusive_observation()
            || !core::ptr::eq(self.captured, inspection.captured)
        {
            return Err(denied());
        }
        let result = (|| {
            let extent = self
                .extent
                .checked_add(units(suffix.len())?)
                .ok_or_else(overflow)?;
            let mut targets = g.try_retained_vector(units(self.entries.as_slice().len())?)?;
            for entry in self.entries.as_slice() {
                if targets.try_push_owned(&entry.target).is_err() {
                    targets.release_checked()?;
                    return Err(overflow());
                }
            }
            let roster = inspection.recheck_exact_captured_roster(targets.as_slice(), g);
            targets.release_checked()?;
            roster?;
            let wal = &self
                .entries
                .as_slice()
                .get(self.wal_index)
                .ok_or_else(denied)?
                .target;
            inspection.matches_prior_wal(wal, self.prior, g)?;
            for entry in self.entries.as_slice() {
                if let Some(member) = &entry.immutable {
                    inspection.recheck(member, g)?;
                }
            }
            let (held, _) = wal.original.as_ref().ok_or_else(denied)?;
            self.check_file_image(held, suffix, g)?;
            inspection.member_path(wal.name()?, g, |path, g| {
                let (current, id) = inspection.member_file(path)?;
                if id != self.prior.file {
                    return Err(denied());
                }
                self.check_file_image(&current, suffix, g)?;
                let (again, id) = inspection.member_file(path)?;
                if id != self.prior.file || again.metadata().map_err(io)?.len() != extent {
                    return Err(denied());
                }
                Ok(())
            })?;
            inspection.matches_prior_wal(wal, self.prior, g)?;
            inspection.validate(g)
        })();
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    /// Re-observe independent fresh exclusive custody over exact independently
    /// retained original roster, with no need to recapture original targets.
    pub fn recheck_fresh_exclusive_original(
        &self,
        inspection: &FixtureReadInspection<'c, 'r, 'p>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.retired.load(Ordering::Acquire) {
            return Err(denied());
        }
        self.check_under(inspection, g)
    }
    /// Independent fresh actual exclusive read-only observation. Compare the
    /// supplied captured roster with retained exact original physical roster,
    /// then independently recheck every original member and full WAL.
    pub fn recheck_fresh_exclusive(
        &self,
        inspection: &FixtureReadInspection<'c, 'r, 'p>,
        targets: &[&FixtureReadTarget<'c, 'r, 'p, 'a>],
        wal: &FixtureReadTarget<'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.retired.load(Ordering::Acquire)
            || !self.entries.same_ledger(g)
            || !self.postimage.same_ledger(g)
            || self.failed.load(Ordering::Acquire)
            || !inspection.is_exclusive_observation()
            || !core::ptr::eq(self.captured, inspection.captured)
        {
            return Err(denied());
        }
        let result = (|| {
            if targets.len() != self.entries.as_slice().len()
                || !targets
                    .get(self.wal_index)
                    .is_some_and(|target| core::ptr::eq(*target, wal))
            {
                return Err(denied());
            }
            for (current, old) in targets.iter().zip(self.entries.as_slice()) {
                if current.parent != old.target.parent
                    || current.name.as_slice() != old.target.name.as_slice()
                    || current.original.as_ref().map(|(_, id)| *id)
                        != old.target.original.as_ref().map(|(_, id)| *id)
                {
                    return Err(denied());
                }
            }
            inspection.recheck_exact_captured_roster(targets, g)?;
            self.check_under(inspection, g)
        })();
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    /// Consume an actual independently acquired exclusive observation and the
    /// original retired witness, retaining both across independent typed replay.
    /// Refusal returns both owners with the actual lock still held.
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    #[allow(clippy::result_large_err)] // exact two original owners on refusal; no uncharged heap
    pub fn into_fresh_exclusive(
        self,
        inspection: FixtureReadInspection<'c, 'r, 'p>,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<
        FixturePrivateSuccessorObservation<'c, 'r, 'p, 'a>,
        (Self, FixtureReadInspection<'c, 'r, 'p>, G1vError),
    > {
        if let Err(e) = self.recheck_fresh_exclusive_original(&inspection, g) {
            return Err((self, inspection, e));
        }
        let Some(entry) = self.entries.as_slice().get(self.wal_index) else {
            self.failed.store(true, Ordering::Release);
            return Err((self, inspection, denied()));
        };
        let actual = match inspection.read_captured(&entry.target, g) {
            Ok(Some(member)) => member,
            Ok(None) => {
                self.failed.store(true, Ordering::Release);
                return Err((self, inspection, denied()));
            }
            Err(e) => {
                self.failed.store(true, Ordering::Release);
                return Err((self, inspection, e));
            }
        };
        let result = (|| {
            g.consume_work(self.extent)?;
            if actual.bytes() != self.bytes() {
                return Err(denied());
            }
            inspection.recheck(&actual, g)?;
            self.recheck_fresh_exclusive_original(&inspection, g)
        })();
        if let Err(e) = result {
            self.failed.store(true, Ordering::Release);
            let cleanup = actual.release_checked();
            return Err((self, inspection, cleanup.err().unwrap_or(e)));
        }
        Ok(FixturePrivateSuccessorObservation {
            witness: self,
            inspection,
            actual,
        })
    }

    pub fn release_checked(self, g: &RequestGrant<'a>) -> Result<()> {
        let Self {
            mut entries,
            postimage,
            ..
        } = self;
        if !entries.same_ledger(g) || !postimage.same_ledger(g) {
            // Original nested charges must remain unresolved when foreign
            // consuming disposal prevents the exact owner from settling.
            // Nested charged backing is held in each entry; explicitly move
            // it to unresolved accounting below rather than ordinary refund.
            while let Some(entry) = entries.swap_remove_owned(0) {
                let FixturePostAppendEntry { target, immutable } = entry;
                target.name.into_charged().retain_unresolved();
                if let Some(member) = immutable {
                    member.name.into_charged().retain_unresolved();
                    member.bytes.into_charged().retain_unresolved();
                }
            }
            entries.retain_unresolved();
            postimage.into_charged().retain_unresolved();
            return Err(denied());
        }
        settle_post_append_entries(entries).and(postimage.into_charged().release_checked())
    }
}

/// Exact original physical continuation across checked old-owner retirement,
/// independent fresh actual read-back and continuously retained exclusive
/// read-only custody. No semantic claim or writable conversion.
///
/// ```compile_fail
/// use samueldb_platform::{FixturePrivateSuccessorObservation, FixturePrivateWritableCustody};
/// fn no_writer<'c,'r,'p,'a>(s: FixturePrivateSuccessorObservation<'c,'r,'p,'a>) -> FixturePrivateWritableCustody<'c,'r,'p,'a> { s }
/// ```
#[cfg(feature = "private-staging-plan-disposition-fixture")]
pub struct FixturePrivateSuccessorObservation<'c, 'r, 'p, 'a> {
    witness: FixturePrivatePostAppendWitness<'c, 'r, 'p, 'a>,
    actual: FixtureReadMember<'c, 'r, 'p, 'a>,
    inspection: FixtureReadInspection<'c, 'r, 'p>,
}

#[cfg(feature = "private-staging-plan-disposition-fixture")]
impl<'c, 'r, 'p, 'a> FixturePrivateSuccessorObservation<'c, 'r, 'p, 'a> {
    /// The independently freshly read actual WAL bytes, not the old witness.
    pub fn bytes(&self) -> &[u8] {
        self.actual.bytes()
    }
    pub fn extent(&self) -> u64 {
        self.witness.extent()
    }
    pub fn selection(&self) -> FixturePrivateAppendSelection {
        self.witness.selection()
    }
    pub fn prior_wal(&self) -> WalWitness {
        self.witness.prior_wal()
    }
    /// Recheck held fresh member plus original complete roster and image
    /// without releasing the same exclusive lock used for fresh observation.
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        self.witness
            .recheck_fresh_exclusive_original(&self.inspection, g)?;
        let result = (|| {
            g.consume_work(self.witness.extent)?;
            if self.actual.bytes() != self.witness.bytes() {
                return Err(denied());
            }
            self.inspection.recheck(&self.actual, g)?;
            self.witness
                .recheck_fresh_exclusive_original(&self.inspection, g)
        })();
        if result.is_err() {
            self.witness.failed.store(true, Ordering::Release);
        }
        result
    }
    /// Bind the actual continuously retained exclusive observation to one
    /// separately qualified next private runtime selection. No new file open,
    /// writable descriptor, semantic authority or possible submission.
    #[cfg(feature = "private-staging-next-owner-fixture")]
    #[allow(clippy::result_large_err)] // exact original observation on refusal, no hidden allocation
    pub fn into_next_custody(
        self,
        next: FixturePrivateAppendSelection,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<FixturePrivateNextCustody<'c, 'r, 'p, 'a>, (Self, G1vError)> {
        let prior = self.selection();
        if !next.valid()
            || next.store != prior.store
            || next.runtime_incarnation <= prior.runtime_incarnation
            || next.runtime_fence <= prior.runtime_fence
            || next.expected_offset != self.extent()
        {
            return Err((self, denied()));
        }
        if let Err(e) = self.recheck(g) {
            return Err((self, e));
        }
        Ok(FixturePrivateNextCustody {
            observation: self,
            next,
        })
    }

    /// Settle dependent physical observations before actual checked unlock.
    /// A failed final verification/cleanup cannot report successful disposition.
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        let checked = self.recheck(g);
        self.dispose_checked(g, checked)
    }
    fn dispose_checked(self, g: &mut RequestGrant<'a>, checked: Result<()>) -> Result<()> {
        let Self {
            witness,
            inspection,
            actual,
        } = self;
        let own = if actual.bytes.same_ledger(g) && actual.name.same_ledger(g) {
            actual.release_checked()
        } else {
            actual.bytes.into_charged().retain_unresolved();
            actual.name.into_charged().retain_unresolved();
            drop(actual.file);
            Err(denied())
        };
        let original = witness.release_checked(g);
        let unlock = inspection.release_read_checked(g);
        checked.and(own).and(original).and(unlock)
    }
}

/// Move-only provider-local, read-only ownership of the exact independently
/// retained physical postimage under the same fresh exclusive lock. The next
/// projected coordinates bind but do not authorize a semantic transaction.
///
/// ```compile_fail
/// use samueldb_platform::{FixturePrivateNextCustody, FixturePrivateWritableCustody};
/// fn no_writer<'c,'r,'p,'a>(s: FixturePrivateNextCustody<'c,'r,'p,'a>) -> FixturePrivateWritableCustody<'c,'r,'p,'a> { s }
/// ```
#[cfg(feature = "private-staging-next-owner-fixture")]
pub struct FixturePrivateNextCustody<'c, 'r, 'p, 'a> {
    observation: FixturePrivateSuccessorObservation<'c, 'r, 'p, 'a>,
    next: FixturePrivateAppendSelection,
}

#[cfg(feature = "private-staging-next-owner-fixture")]
impl<'c, 'r, 'p, 'a> FixturePrivateNextCustody<'c, 'r, 'p, 'a> {
    pub fn bytes(&self) -> &[u8] {
        self.observation.bytes()
    }
    pub fn extent(&self) -> u64 {
        self.observation.extent()
    }
    pub fn prior_selection(&self) -> FixturePrivateAppendSelection {
        self.observation.selection()
    }
    pub fn selection(&self) -> FixturePrivateAppendSelection {
        self.next
    }
    pub fn prior_wal(&self) -> WalWitness {
        self.observation.prior_wal()
    }
    pub fn recheck(
        &self,
        next: FixturePrivateAppendSelection,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if next != self.next {
            return Err(denied());
        }
        self.observation.recheck(g)
    }
    /// Adopt only the exact same prior WAL under the unchanged held lock and
    /// precharge one nonempty selected suffix. No write until append_once.
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    #[allow(clippy::result_large_err)] // exact original owner returned without hidden allocation
    pub fn prepare_next_append(
        self,
        selection: FixturePrivateAppendSelection,
        suffix: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<FixturePrivateNextWalAppend<'c, 'r, 'p, 'a>, (Self, G1vError)> {
        if selection != self.next
            || suffix.is_empty()
            || !self.observation.actual.bytes.same_ledger(g)
        {
            return Err((self, denied()));
        }
        let prepared = (|| {
            let length = units(suffix.len())?;
            let end = self.extent().checked_add(length).ok_or_else(overflow)?;
            g.check_input_bytes(length)?;
            self.recheck(selection, g)?;
            let witness = &self.observation.witness;
            let inspection = &self.observation.inspection;
            let target = &witness
                .entries
                .as_slice()
                .get(witness.wal_index)
                .ok_or_else(denied)?
                .target;
            let file = inspection.member_path(target.name()?, g, |path, _| {
                let (file, id) = checked_file(path, true)?;
                if id != witness.prior.file {
                    return Err(denied());
                }
                Ok(file)
            })?;
            witness.check_file(&file, g)?;
            let mut retained = ByteBuffer::allocate(g, length, false)?;
            let checked = (|| {
                g.consume_work(length)?;
                retained.try_extend_from_slice(suffix)?;
                self.recheck(selection, g)?;
                witness.check_file(&file, g)
            })();
            if let Err(e) = checked {
                retained.into_charged().release_checked()?;
                return Err(e);
            }
            Ok((file, retained, end))
        })();
        match prepared {
            Ok((file, suffix, end)) => Ok(FixturePrivateNextWalAppend {
                custody: self,
                file,
                suffix,
                end,
                state: FixturePrivateAppendState::Prepared,
                postimage_custody: None,
            }),
            Err(e) => {
                self.observation
                    .witness
                    .failed
                    .store(true, Ordering::Release);
                Err((self, e))
            }
        }
    }
    /// Owner-local exact physical settlement and unlock, only after its own
    /// typed dependent obligations were disposed. No effect or terminal row.
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        self.observation.release_checked(g)
    }
    /// A dependent typed-owner failure is never an affirmative physical
    /// disposition. Keep original proof unresolved and independently settle
    /// owned physical backing and checked actual unlock.
    pub fn release_unresolved_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        self.observation
            .witness
            .failed
            .store(true, Ordering::Release);
        self.observation.dispose_checked(g, Err(unresolved()))
    }
}

/// One exact next private physical suffix under the unchanged original
/// exclusive lock. No raw writable descriptor, ordinary Fence or new effect.
///
/// ```compile_fail
/// use samueldb_platform::{FixturePrivateNextWalAppend, Fence};
/// fn no_writer<'c,'r,'p,'a>(s: FixturePrivateNextWalAppend<'c,'r,'p,'a>) -> Fence<'r,'p> { s }
/// ```
#[cfg(feature = "private-staging-next-dispatch-fixture")]
pub struct FixturePrivateNextWalAppend<'c, 'r, 'p, 'a> {
    file: File,
    suffix: ByteBuffer<'a>,
    custody: FixturePrivateNextCustody<'c, 'r, 'p, 'a>,
    end: u64,
    state: FixturePrivateAppendState,
    postimage_custody: Option<samueldb_resource::BufferCustody<'a>>,
}

#[cfg(feature = "private-staging-next-dispatch-fixture")]
impl<'a> FixturePrivateNextWalAppend<'_, '_, '_, 'a> {
    pub fn selection(&self) -> FixturePrivateAppendSelection {
        self.custody.selection()
    }
    pub fn possible_submission(&self) -> bool {
        !matches!(
            self.state,
            FixturePrivateAppendState::Prepared | FixturePrivateAppendState::Refused
        )
    }
    fn binding(
        &self,
        selection: FixturePrivateAppendSelection,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        if selection != self.selection()
            || !self.suffix.same_ledger(g)
            || self
                .custody
                .observation
                .witness
                .failed
                .load(Ordering::Acquire)
        {
            return Err(denied());
        }
        Ok(())
    }
    fn latch_unknown(&mut self) {
        self.state = FixturePrivateAppendState::Unknown;
        self.custody
            .observation
            .witness
            .failed
            .store(true, Ordering::Release);
    }
    fn check_image(&self, suffix: &[u8], g: &mut RequestGrant<'a>) -> Result<()> {
        let observation = &self.custody.observation;
        let witness = &observation.witness;
        if !witness.retired.load(Ordering::Acquire) || !observation.actual.bytes.same_ledger(g) {
            return Err(denied());
        }
        g.consume_work(witness.extent)?;
        if observation.actual.bytes() != witness.bytes() {
            return Err(denied());
        }
        witness.check_under_image(&observation.inspection, suffix, g)?;
        witness.check_file_image(&observation.actual.file, suffix, g)?;
        witness.check_file_image(&self.file, suffix, g)
    }
    pub fn append_once(
        &mut self,
        selection: FixturePrivateAppendSelection,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.append_inner(
            selection,
            g,
            #[cfg(test)]
            None,
        )
    }
    fn append_inner(
        &mut self,
        selection: FixturePrivateAppendSelection,
        g: &mut RequestGrant<'a>,
        #[cfg(test)] interrupt: Option<usize>,
    ) -> Result<()> {
        self.binding(selection, g)?;
        if self.state != FixturePrivateAppendState::Prepared {
            return Err(denied());
        }
        let length = units(self.suffix.len())?;
        g.check_input_bytes(length)?;
        g.consume_work(length)?;
        if let Err(e) = self.check_image(&[], g) {
            self.state = FixturePrivateAppendState::Refused;
            self.custody
                .observation
                .witness
                .failed
                .store(true, Ordering::Release);
            return Err(e);
        }
        #[cfg(test)]
        if interrupt.is_some_and(|at| at == 0 || at >= self.suffix.len()) {
            return Err(denied());
        }
        self.state = FixturePrivateAppendState::Possible;
        let result = (|| {
            let mut at = 0usize;
            while at < self.suffix.len() {
                g.consume_work(1)?;
                let offset = self
                    .custody
                    .extent()
                    .checked_add(units(at)?)
                    .ok_or_else(overflow)?;
                #[cfg(test)]
                let limit = interrupt.unwrap_or(self.suffix.len());
                #[cfg(not(test))]
                let limit = self.suffix.len();
                #[cfg(test)]
                if at >= limit {
                    return Err(unresolved());
                }
                let n = self
                    .file
                    .write_at(&self.suffix.as_slice()[at..limit], offset)
                    .map_err(io)?;
                if n == 0 {
                    return Err(unresolved());
                }
                at = at.checked_add(n).ok_or_else(overflow)?;
            }
            self.check_image(self.suffix.as_slice(), g)
        })();
        if result.is_err() {
            self.latch_unknown();
            return Err(unresolved());
        }
        self.state = FixturePrivateAppendState::Written;
        Ok(())
    }
    pub fn barrier(
        &mut self,
        selection: FixturePrivateAppendSelection,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.binding(selection, g)?;
        if self.state != FixturePrivateAppendState::Written {
            return Err(denied());
        }
        let result = (|| {
            self.check_image(self.suffix.as_slice(), g)?;
            self.file.sync_all().map_err(io)?;
            self.check_image(self.suffix.as_slice(), g)
        })();
        if result.is_err() {
            self.latch_unknown();
            return Err(unresolved());
        }
        self.state = FixturePrivateAppendState::Barriered;
        Ok(())
    }
    pub fn readback(
        &mut self,
        selection: FixturePrivateAppendSelection,
        g: &mut RequestGrant<'a>,
    ) -> Result<ByteBuffer<'a>> {
        self.binding(selection, g)?;
        if self.state != FixturePrivateAppendState::Barriered {
            return Err(denied());
        }
        if let Err(e) = g.check_input_bytes(self.end) {
            self.latch_unknown();
            return Err(e);
        }
        let mut output = match ByteBuffer::allocate(g, self.end, false) {
            Ok(v) => v,
            Err(e) => {
                self.latch_unknown();
                return Err(e);
            }
        };
        let result = (|| {
            self.check_image(self.suffix.as_slice(), g)?;
            for _ in 0..self.end {
                output.try_push(0)?;
            }
            g.consume_work(self.end)?;
            let observation = &self.custody.observation;
            let witness = &observation.witness;
            let target = &witness
                .entries
                .as_slice()
                .get(witness.wal_index)
                .ok_or_else(denied)?
                .target;
            observation
                .inspection
                .member_path(target.name()?, g, |path, _| {
                    let (reader, id) = observation.inspection.member_file(path)?;
                    if id != witness.prior.file || reader.metadata().map_err(io)?.len() != self.end
                    {
                        return Err(denied());
                    }
                    reader.read_exact_at(output.as_mut_slice(), 0).map_err(io)
                })?;
            let prefix = self.custody.bytes();
            if output.as_slice().get(..prefix.len()) != Some(prefix)
                || output.as_slice().get(prefix.len()..) != Some(self.suffix.as_slice())
            {
                return Err(denied());
            }
            self.check_image(self.suffix.as_slice(), g)
        })();
        if result.is_err() {
            self.latch_unknown();
            output.into_charged().release_checked()?;
            return Err(unresolved());
        }
        self.postimage_custody = Some(output.original_custody());
        self.state = FixturePrivateAppendState::ReadbackVerified;
        Ok(output)
    }
    pub fn recheck_confirmed_image(
        &mut self,
        selection: FixturePrivateAppendSelection,
        actual: &ByteBuffer<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.binding(selection, g)?;
        if self.state != FixturePrivateAppendState::ReadbackVerified {
            return Err(denied());
        }
        let result = (|| {
            let custody = self.postimage_custody.ok_or_else(denied)?;
            if !actual.matches_original_custody(custody) || units(actual.len())? != self.end {
                return Err(denied());
            }
            g.consume_work(self.end)?;
            let prefix = self.custody.bytes();
            if actual.as_slice().get(..prefix.len()) != Some(prefix)
                || actual.as_slice().get(prefix.len()..) != Some(self.suffix.as_slice())
            {
                return Err(denied());
            }
            self.check_image(self.suffix.as_slice(), g)
        })();
        if result.is_err() {
            self.latch_unknown();
        }
        result
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        let status = if self.binding(self.selection(), g).is_err() {
            Err(unresolved())
        } else {
            match self.state {
                FixturePrivateAppendState::Prepared => self.check_image(&[], g),
                FixturePrivateAppendState::ReadbackVerified => {
                    self.check_image(self.suffix.as_slice(), g)
                }
                _ => Err(unresolved()),
            }
        };
        self.dispose(g, status)
    }
    pub fn release_unresolved_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        self.custody
            .observation
            .witness
            .failed
            .store(true, Ordering::Release);
        self.dispose(g, Err(unresolved()))
    }
    fn dispose(self, g: &mut RequestGrant<'a>, status: Result<()>) -> Result<()> {
        let Self {
            file,
            suffix,
            custody,
            ..
        } = self;
        drop(file);
        let matching = suffix.same_ledger(g);
        let mut backing = suffix.into_charged();
        let settlement = if matching {
            backing.release_checked()
        } else {
            backing.retain_unresolved();
            Err(denied())
        };
        let checked = status.and(settlement);
        custody.observation.dispose_checked(g, checked)
    }
}

#[cfg(feature = "d1c-process-crash-verify")]
impl<'c, 'r, 'p> FixtureReadInspection<'c, 'r, 'p> {
    /// Indicates exclusively acquired original anchor read-only custody,
    /// not semantic authorization or a writer token.
    pub fn is_exclusive_observation(&self) -> bool {
        self.exclusive
    }
    /// Consume actual read-only inspection after its owner has independently
    /// disposed dependent members. Check exact captured namespace and unlock.
    pub fn release_read_checked(self, g: &mut RequestGrant<'_>) -> Result<()> {
        let validation = self.validate(g);
        let unlock = self.lock.unlock().map_err(io);
        validation.and(unlock)
    }
    /// Consuming qualification; on refusal return exact original inspection
    /// so its owner can settle dependent charged members before checked unlock.
    pub fn into_private_append_custody<'a>(
        self,
        evidence: FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<FixtureAppendCustody<'c, 'r, 'p, 'a>, (Self, G1vError)> {
        let wal_target = match self.validate_private_append(&evidence, g) {
            Ok(index) => index,
            Err(e) => return Err((self, e)),
        };
        let count = match units(evidence.targets.len()) {
            Ok(n) => n,
            Err(e) => return Err((self, e)),
        };
        let mut bindings = match g.try_retained_vector(count) {
            Ok(v) => v,
            Err(e) => return Err((self, e)),
        };
        let captured = (|| {
            let mut members = evidence.members.iter().copied();
            for target in evidence.targets {
                g.consume_work(1)?;
                let member = if target.present() {
                    let member = members.next().ok_or_else(denied)?;
                    Some((
                        member.name.original_custody(),
                        member.bytes.original_custody(),
                    ))
                } else {
                    None
                };
                let binding = FixtureAppendBinding {
                    target_name: target.name.original_custody(),
                    member,
                };
                bindings.try_push_owned(binding).map_err(|_| overflow())?;
            }
            if members.next().is_some() {
                return Err(denied());
            }
            self.validate_private_append(&evidence, g)?;
            Ok(())
        })();
        if let Err(e) = captured {
            let error = bindings.release_checked().err().unwrap_or(e);
            return Err((self, error));
        }
        Ok(FixtureAppendCustody {
            inspection: self,
            bindings,
            prior: evidence.prior,
            wal_target,
            failed: AtomicBool::new(false),
        })
    }
    fn validate_private_append<'a>(
        &self,
        evidence: &FixtureAppendEvidence<'_, 'c, 'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<usize> {
        if !self.is_exclusive_observation() {
            return Err(denied());
        }
        self.recheck_exact_captured_roster(evidence.targets, g)?;
        self.matches_prior_wal(evidence.original, evidence.prior, g)?;
        let mut wal_target = None;
        let mut members = evidence.members.iter().copied();
        for (idx, target) in evidence.targets.iter().enumerate() {
            if !target.present() {
                continue;
            }
            let member = members.next().ok_or_else(denied)?;
            if target.parent != member.parent
                || target.name.as_slice() != member.name.as_slice()
                || !target
                    .original
                    .as_ref()
                    .is_some_and(|(_, id)| *id == member.id)
            {
                return Err(denied());
            }
            self.recheck(member, g)?;
            if core::ptr::eq(*target, evidence.original)
                && (!core::ptr::eq(member, evidence.actual) || wal_target.replace(idx).is_some())
            {
                return Err(denied());
            }
        }
        if members.next().is_some() {
            return Err(denied());
        }
        let length = units(evidence.exact.len())?;
        g.check_input_bytes(length)?;
        g.consume_work(length)?;
        if evidence.actual.bytes() != evidence.exact {
            return Err(denied());
        }
        self.recheck_exact_captured_roster(evidence.targets, g)?;
        self.matches_prior_wal(evidence.original, evidence.prior, g)?;
        wal_target.ok_or_else(denied)
    }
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
    /// Recheck exactly the supplied original captured present/absent roster
    /// under this actual read-only custody. All fixed layout directories and
    /// the lock are counted; no discovered extra names or aliases qualify.
    pub fn recheck_exact_captured_roster<'a>(
        &self,
        targets: &[&FixtureReadTarget<'c, 'r, 'p, 'a>],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.validate(g)?;
        let mut keys = g.try_retained_vector(units(targets.len())?)?;
        let plan = (|| {
            let mut counts = [4u64, 0, 0, 0];
            for target in targets {
                if !core::ptr::eq(self.captured, target.captured) || !target.name.same_ledger(g) {
                    return Err(denied());
                }
                let name = target.name()?;
                g.consume_work(1)?;
                if target.present() {
                    counts[name.parent().index()] = counts[name.parent().index()]
                        .checked_add(1)
                        .ok_or_else(overflow)?;
                }
                keys.try_push_owned(name).map_err(|_| overflow())?;
            }
            authority_sort_names(keys.as_mut_slice(), g)?;
            for pair in keys.as_slice().windows(2) {
                if authority_name_order(pair[0], pair[1], g)? != core::cmp::Ordering::Less {
                    return Err(denied());
                }
            }
            Ok(counts)
        })();
        keys.release_checked()?;
        let counts = plan?;
        for role in [Parent::Root, Parent::Manifests, Parent::Data, Parent::Wal] {
            path_call(
                self.captured.parent.path,
                Parent::Root,
                Some("store"),
                g,
                |root, g| {
                    path_call(root, role, None, g, |p, g| {
                        let mut count = 0u64;
                        for entry in fs::read_dir(p).map_err(io)? {
                            g.consume_work(1)?;
                            entry.map_err(io)?;
                            count = count.checked_add(1).ok_or_else(overflow)?;
                            if count > counts[role.index()] {
                                return Err(denied());
                            }
                        }
                        if count != counts[role.index()] {
                            return Err(denied());
                        }
                        Ok(())
                    })
                },
            )?;
        }
        for target in targets {
            self.recheck_target(target, g)?;
        }
        self.validate(g)
    }
    /// Compare the exact originally captured WAL object against the old
    /// writer's inert witness. New read-only custody does not share its
    /// historical fence generation or confer a writer/receipt.
    pub fn matches_prior_wal<'a>(
        &self,
        target: &FixtureReadTarget<'c, 'r, 'p, 'a>,
        expected: WalWitness,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let scope = self.captured.parent.scope;
        if expected.root.root != self.captured.ids[0]
            || expected.root.provider != scope.provider
            || expected.root.qualification != scope.qualification_generation
            || target.parent != Parent::Wal
            || !target
                .original
                .as_ref()
                .is_some_and(|(_, id)| *id == expected.file)
        {
            return Err(denied());
        }
        self.recheck_target(target, g)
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
    marker: OnceCell<StagedRestoreMarker<'a>>,
}
struct StagedRestoreMember<'s> {
    file: File,
    id: FileId,
    expected: &'s [u8],
}

struct StagedRestoreMarker<'a> {
    file: File,
    id: FileId,
    bytes: ByteBuffer<'a>,
}
const CANDIDATE_PENDING: &str = "candidate-pending";
const CANDIDATE_MARKER: &str = "candidate-ready";
fn checked_ancestors(
    path: &Path,
    excluded: Option<FileId>,
    g: &mut RequestGrant<'_>,
) -> Result<FileId> {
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
        if !meta.file_type().is_dir() || excluded == Some(id) {
            return Err(denied());
        }
        if first.is_none() {
            first = Some(id);
        }
    }
    first.ok_or_else(denied)
}

fn stage_ancestors(path: &Path, source: FileId, g: &mut RequestGrant<'_>) -> Result<FileId> {
    checked_ancestors(path, Some(source), g)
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
                marker: OnceCell::new(),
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
        self.check_named_bytes(text, &member.file, member.id, member.expected, g)
    }
    fn check_named_bytes(
        &self,
        text: &str,
        original: &File,
        expected_id: FileId,
        expected: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        let n = units(expected.len())?;
        g.consume_work(n)?;
        path_call(self.path, Parent::Root, Some(text), g, |path, g| {
            let (current, id) = checked_file(path, false)?;
            if id != expected_id
                || FileId::from(&original.metadata().map_err(io)?) != expected_id
                || original.metadata().map_err(io)?.len() != n
                || current.metadata().map_err(io)?.len() != n
            {
                return Err(denied());
            }
            let mut offset = 0u64;
            let mut scratch = [0u8; 4096];
            for part in expected.chunks(scratch.len()) {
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
            if id != expected_id || again.metadata().map_err(io)?.len() != n {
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
    fn check_roster(&self, extra: u64, g: &mut RequestGrant<'a>) -> Result<()> {
        self.recheck(g)?;
        if units(self.members.as_slice().len())? != self.expected_members {
            return Err(denied());
        }
        let expected = self
            .expected_members
            .checked_add(extra)
            .ok_or_else(overflow)?;
        let mut count = 0u64;
        for entry in fs::read_dir(self.path).map_err(io)? {
            g.consume_work(1)?;
            entry.map_err(io)?;
            count = count.checked_add(1).ok_or_else(overflow)?;
            if count > expected {
                return Err(denied());
            }
        }
        if count != expected {
            return Err(denied());
        }
        for (index, member) in self.members.as_slice().iter().enumerate() {
            self.check_member(units(index)?, member, g)?;
        }
        self.recheck(g)
    }
    fn check_complete(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.lineage.matches_grant(g) {
            return Err(denied());
        }
        let result = (|| {
            self.check_roster(u64::from(self.marker.get().is_some()), g)?;
            path_call(
                self.path,
                Parent::Root,
                Some(CANDIDATE_PENDING),
                g,
                |p, _| prove_absent(p),
            )?;
            if let Some(marker) = self.marker.get() {
                self.check_named_bytes(
                    CANDIDATE_MARKER,
                    &marker.file,
                    marker.id,
                    marker.bytes.as_slice(),
                    g,
                )?;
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
                if let Some(marker) = original.marker.take() {
                    let mut data = marker.bytes.into_charged();
                    data.retain_unresolved();
                }
                Err(denied())
            }
        }
    }
    fn release_original(mut self, g: &mut RequestGrant<'a>) -> Result<()> {
        let result = self.verify_complete(g);
        let marker_settlement = self.marker.take().map_or(Ok(()), |marker| {
            marker.bytes.into_charged().release_checked()
        });
        let settlement = self.members.release_checked();
        let unlock = self.directory.unlock().map_err(io);
        result.and(marker_settlement).and(settlement).and(unlock)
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
    /// Publish a fixed inert local marker inside this exact fresh stage, only
    /// while the same complete original readback slices remain borrowed.
    /// Marker bytes describe a semantic owner candidate, not provider authority.
    pub fn publish_candidate_marker<'v, 'm>(
        &'v self,
        observed: &[&[u8]],
        marker: &'m [u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<LocalRestoreMarkerObservation<'v, 'm>> {
        self.publish_marker_inner(
            observed,
            marker,
            g,
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            None,
        )
    }
    fn publish_marker_inner<'v, 'm>(
        &'v self,
        observed: &[&[u8]],
        marker: &'m [u8],
        g: &mut RequestGrant<'a>,
        #[cfg(all(test, feature = "d1c-process-crash-verify"))] interrupt: Option<u8>,
    ) -> Result<LocalRestoreMarkerObservation<'v, 'm>> {
        let stage = &*self.stage;
        let readbacks = self.readbacks.as_ref().ok_or_else(denied)?;
        if !stage.lineage.matches_grant(g)
            || stage.marker.get().is_some()
            || marker.is_empty()
            || observed.len() != readbacks.as_slice().len()
            || observed
                .iter()
                .zip(readbacks.as_slice())
                .any(|(expected, actual)| !std::ptr::eq(*expected, actual.as_slice()))
        {
            return Err(denied());
        }
        let count = units(marker.len())?;
        g.check_input_bytes(count)?;
        stage.check_complete(g)?;
        g.consume_work(count)?;
        let mut bytes = ByteBuffer::allocate(g, count, false)?;
        if let Err(e) = bytes.try_extend_from_slice(marker) {
            bytes.into_charged().release_checked()?;
            return Err(e);
        }
        let mut submitted = false;
        let published = (|| {
            // Both names fixed by this owner, never archive or caller paths.
            path_call(
                stage.path,
                Parent::Root,
                Some(CANDIDATE_MARKER),
                g,
                |p, _| prove_absent(p),
            )?;
            let (file, id) = path_call(
                stage.path,
                Parent::Root,
                Some(CANDIDATE_PENDING),
                g,
                |p, g| {
                    prove_absent(p)?;
                    submitted = true;
                    let mut file = exclusive(p)?;
                    #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                    if interrupt == Some(1) {
                        write_all_checked(&mut file, &bytes.as_slice()[..bytes.len() / 2], g)?;
                        interrupt_marker_fixture(interrupt, 1);
                    }
                    write_all_checked(&mut file, bytes.as_slice(), g)?;
                    file.sync_all().map_err(io)?;
                    let id = FileId::from(&file.metadata().map_err(io)?);
                    Ok((file, id))
                },
            )?;
            stage.directory.sync_all().map_err(io)?;
            stage.parent.sync_all().map_err(io)?;
            stage.check_named_bytes(CANDIDATE_PENDING, &file, id, bytes.as_slice(), g)?;
            stage.check_roster(1, g)?;
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            interrupt_marker_fixture(interrupt, 2);
            // A hard link, unlike rename, never replaces the target. Both
            // names refer to the same already-synced complete file.
            path_call(
                stage.path,
                Parent::Root,
                Some(CANDIDATE_PENDING),
                g,
                |pending, g| {
                    path_call(
                        stage.path,
                        Parent::Root,
                        Some(CANDIDATE_MARKER),
                        g,
                        |ready, g| {
                            prove_absent(ready)?;
                            fs::hard_link(pending, ready).map_err(io)?;
                            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                            interrupt_marker_fixture(interrupt, 3);
                            for p in [pending, ready] {
                                let meta = fs::symlink_metadata(p).map_err(io)?;
                                if !meta.file_type().is_file()
                                    || FileId::from(&meta) != id
                                    || meta.nlink() != 2
                                    || meta.len() != count
                                {
                                    return Err(denied());
                                }
                            }
                            stage.directory.sync_all().map_err(io)?;
                            stage.check_roster(2, g)?;
                            let meta = fs::symlink_metadata(pending).map_err(io)?;
                            if FileId::from(&meta) != id || meta.nlink() != 2 {
                                return Err(denied());
                            }
                            // Remove only our exact original pending name. No rename
                            // overwrite or deletion of source/other target members.
                            fs::remove_file(pending).map_err(io)?;
                            Ok(())
                        },
                    )
                },
            )?;
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            interrupt_marker_fixture(interrupt, 4);
            file.sync_all().map_err(io)?;
            stage.directory.sync_all().map_err(io)?;
            stage.parent.sync_all().map_err(io)?;
            stage.check_named_bytes(CANDIDATE_MARKER, &file, id, bytes.as_slice(), g)?;
            // Actual independent readback replaces the temporary input copy.
            g.consume_work(count)?;
            file.read_exact_at(bytes.as_mut_slice(), 0).map_err(io)?;
            if bytes.as_slice() != marker {
                return Err(denied());
            }
            stage.check_named_bytes(CANDIDATE_MARKER, &file, id, bytes.as_slice(), g)?;
            stage.check_roster(1, g)?;
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            interrupt_marker_fixture(interrupt, 5);
            Ok((file, id))
        })();
        match published {
            Ok((file, id)) => {
                // Single complete original owner observation, not semantic
                // qualification. Stage postcheck covers whole original roster.
                if let Err(marker) = stage.marker.set(StagedRestoreMarker { file, id, bytes }) {
                    marker.bytes.into_charged().release_checked()?;
                    stage.failed.store(true, Ordering::Release);
                    return Err(unresolved());
                }
                stage.check_complete(g).map_err(|_| unresolved())?;
                Ok(LocalRestoreMarkerObservation {
                    original: marker,
                    bytes: stage.marker.get().ok_or_else(denied)?.bytes.as_slice(),
                })
            }
            Err(e) => {
                stage.failed.store(true, Ordering::Release);
                bytes.into_charged().release_checked()?;
                Err(if submitted { unresolved() } else { e })
            }
        }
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
/// Actual locally synchronized inert marker observation tied to the exact
/// original readback borrow. Not a publication authority or writable handle.
/// It cannot outlive its exact original readback.
/// ```compile_fail
/// use samueldb_platform::LocalRestoreReadback;
/// use samueldb_resource::RequestGrant;
/// fn early<'v,'s,'r,'p,'a>(readback:LocalRestoreReadback<'v,'s,'r,'p,'a>,g:&mut RequestGrant<'a>) {
///     let members=[readback.member(0).unwrap()];
///     let marker=readback.publish_candidate_marker(&members,b"marker",g).unwrap();
///     readback.finish_checked(g).unwrap();
///     assert!(!marker.bytes().is_empty());
/// }
/// ```
pub struct LocalRestoreMarkerObservation<'v, 'm> {
    bytes: &'v [u8],
    original: &'m [u8],
}
impl<'v> LocalRestoreMarkerObservation<'v, '_> {
    pub fn bytes(&self) -> &[u8] {
        self.bytes
    }
    /// Consume the sole physical observation against its exact originating
    /// semantic input slice, not an equal-byte independently allocated copy.
    /// Returned bytes remain diagnostic and borrowed from the actual stage.
    pub fn into_actual_bytes(self, original: &[u8]) -> Result<&'v [u8]> {
        if !std::ptr::eq(self.original, original) {
            return Err(denied());
        }
        Ok(self.bytes)
    }
}
#[cfg(all(test, feature = "d1c-process-crash-verify"))]
fn interrupt_marker_fixture(selected: Option<u8>, boundary: u8) {
    if selected == Some(boundary) {
        std::process::exit(75);
    }
}
impl Drop for LocalRestoreReadback<'_, '_, '_, '_, '_> {
    fn drop(&mut self) {
        if self.readbacks.is_some() {
            self.stage.failed.store(true, Ordering::Release);
        }
    }
}
/// Provider-owned fixed bootstrap roles plus safe non-root member names.
/// Native constructs the exact selected archive roster; no archive path is
/// interpreted here. Opposite CURRENT and fabricated ancestors are refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestoreLayoutName<'n> {
    StoreMeta,
    Current(Slot),
    Member(Name<'n>),
}
impl<'n> RestoreLayoutName<'n> {
    fn name(self) -> Result<Name<'n>> {
        match self {
            Self::StoreMeta => Ok(Name::store_meta()),
            Self::Current(slot) => Ok(slot.name()),
            Self::Member(name) if name.parent() != Parent::Root => Ok(name),
            Self::Member(_) => Err(denied()),
        }
    }
}
pub struct RestoreLayoutMember<'n> {
    pub name: RestoreLayoutName<'n>,
    pub bytes: &'n [u8],
}
struct ReadonlyLayoutMember<'a> {
    file: File,
    id: FileId,
    bytes: ByteBuffer<'a>,
}
const DETACHED_ARCHIVE_NAME: &str = "archive-b1";

/// Actual fresh closed private archived-byte fixture, distinct from any
/// database root or writer Fence. Expected immutable source bytes are held
/// as a borrow; the actual independently reread file bytes are charged.
/// No existing file/root adoption, semantic archive validity or external
/// immutable provider qualification is asserted.
/// A retained archive cannot become a writable database Fence.
/// ```compile_fail
/// use samueldb_platform::{DetachedArchiveFixture,Fence};
/// fn promote<'p,'a>(source:DetachedArchiveFixture<'p,'a>)->Fence<'a,'p>{source.into()}
/// ```
/// Target owner borrows the original archive and prevents its early release.
/// ```compile_fail
/// use samueldb_platform::{DetachedArchiveFixture,RestoreLayoutMember};
/// use samueldb_resource::{AttemptLineage,RequestGrant};
/// use std::path::Path;
/// fn early<'p,'a>(source:DetachedArchiveFixture<'p,'a>,path:&Path,roster:&[RestoreLayoutMember<'_>],lineage:AttemptLineage<'a>,g:&mut RequestGrant<'a>) {
///     let target=source.materialize_readonly_layout(path,roster,lineage,g).unwrap();
///     source.release_checked(g).unwrap();
///     assert_eq!(target.member_count(),2);
/// }
/// ```
pub struct DetachedArchiveFixture<'p, 'a> {
    path: &'p Path,
    expected: &'p [u8],
    parent: File,
    parent_id: FileId,
    root: File,
    root_id: FileId,
    anchor: File,
    anchor_id: FileId,
    archive: File,
    archive_id: FileId,
    bytes: ByteBuffer<'a>,
    lineage: AttemptLineage<'a>,
    failed: AtomicBool,
}
impl<'p, 'a> DetachedArchiveFixture<'p, 'a> {
    /// Independently expected bytes enter this exact newly created private
    /// namespace; the fixed archive file is made read-only after writing,
    /// synced and re-opened independently under the actual original lock.
    pub fn provision(
        path: &'p Path,
        expected: &'p [u8],
        lineage: AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        Self::provision_inner(
            path,
            expected,
            lineage,
            g,
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            None,
        )
    }
    fn provision_inner(
        path: &'p Path,
        expected: &'p [u8],
        lineage: AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        #[cfg(all(test, feature = "d1c-process-crash-verify"))] interrupt: Option<u8>,
    ) -> Result<Self> {
        if !lineage.matches_grant(g) || expected.is_empty() {
            return Err(denied());
        }
        let count = units(expected.len())?;
        g.check_input_bytes(count)?;
        let parent_id = checked_ancestors(path, None, g)?;
        let parent = check_dir(path.parent().ok_or_else(denied)?, parent_id)?;
        prove_absent(path)?;
        let mut bytes = ByteBuffer::allocate(g, count, false)?;
        let created = (|| {
            let root = create_layout_dir(path, Parent::Root, g)?;
            let root_id = FileId::from(&root.metadata().map_err(io)?);
            if root_id.dev != parent_id.dev {
                return Err(denied());
            }
            let (anchor, anchor_id) = path_call(path, Parent::Root, Some("lock"), g, |p, _| {
                let file = exclusive(p)?;
                lock(&file)?;
                file.sync_all().map_err(io)?;
                let id = FileId::from(&file.metadata().map_err(io)?);
                Ok((file, id))
            })?;
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            interrupt_detached_archive_fixture(interrupt, 1);
            let (archive, archive_id) = path_call(
                path,
                Parent::Root,
                Some(DETACHED_ARCHIVE_NAME),
                g,
                |p, g| {
                    prove_absent(p)?;
                    let mut file = exclusive(p)?;
                    #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                    if interrupt == Some(2) {
                        write_all_checked(&mut file, &expected[..expected.len() / 2], g)?;
                        interrupt_detached_archive_fixture(interrupt, 2);
                    }
                    write_all_checked(&mut file, expected, g)?;
                    file.set_permissions(fs::Permissions::from_mode(0o400))
                        .map_err(io)?;
                    file.sync_all().map_err(io)?;
                    #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                    interrupt_detached_archive_fixture(interrupt, 3);
                    let id = FileId::from(&file.metadata().map_err(io)?);
                    let (reader, observed) = checked_file(p, false)?;
                    let meta = reader.metadata().map_err(io)?;
                    if id != observed || meta.len() != count || meta.mode() & 0o777 != 0o400 {
                        return Err(denied());
                    }
                    drop(file);
                    Ok((reader, id))
                },
            )?;
            root.sync_all().map_err(io)?;
            parent.sync_all().map_err(io)?;
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            interrupt_detached_archive_fixture(interrupt, 4);
            for _ in 0..count {
                bytes.try_push(0)?;
            }
            g.consume_work(count)?;
            archive.read_exact_at(bytes.as_mut_slice(), 0).map_err(io)?;
            if bytes.as_slice() != expected {
                return Err(denied());
            }
            Ok((root, root_id, anchor, anchor_id, archive, archive_id))
        })();
        let (root, root_id, anchor, anchor_id, archive, archive_id) = match created {
            Ok(value) => value,
            Err(_) => {
                bytes.into_charged().release_checked()?;
                return Err(unresolved());
            }
        };
        let fixture = Self {
            path,
            expected,
            parent,
            parent_id,
            root,
            root_id,
            anchor,
            anchor_id,
            archive,
            archive_id,
            bytes,
            lineage,
            failed: AtomicBool::new(false),
        };
        if fixture.recheck(g).is_err() {
            let _ = fixture.release_checked(g);
            return Err(unresolved());
        }
        Ok(fixture)
    }
    fn recheck_namespace(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if checked_ancestors(self.path, None, g)? != self.parent_id
            || FileId::from(&self.parent.metadata().map_err(io)?) != self.parent_id
            || FileId::from(&self.root.metadata().map_err(io)?) != self.root_id
            || self.root.metadata().map_err(io)?.mode() & 0o777 != 0o700
        {
            return Err(denied());
        }
        let current = check_dir(self.path, self.root_id)?;
        if current.metadata().map_err(io)?.mode() & 0o777 != 0o700 {
            return Err(denied());
        }
        let held = self.anchor.metadata().map_err(io)?;
        if FileId::from(&held) != self.anchor_id
            || held.nlink() != 1
            || held.mode() & 0o777 != 0o600
        {
            return Err(denied());
        }
        path_call(self.path, Parent::Root, Some("lock"), g, |p, _| {
            let (anchor, id) = checked_file(p, false)?;
            if id != self.anchor_id || anchor.metadata().map_err(io)?.mode() & 0o777 != 0o600 {
                return Err(denied());
            }
            Ok(())
        })?;
        let mut count = 0u64;
        for entry in fs::read_dir(self.path).map_err(io)? {
            g.consume_work(1)?;
            entry.map_err(io)?;
            count = count.checked_add(1).ok_or_else(overflow)?;
            if count > 2 {
                return Err(denied());
            }
        }
        if count != 2 {
            return Err(denied());
        }
        Ok(())
    }
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.lineage.matches_grant(g) || self.failed.load(Ordering::Acquire) {
            return Err(denied());
        }
        let result = (|| {
            self.recheck_namespace(g)?;
            let n = units(self.bytes.len())?;
            g.consume_work(n)?;
            if self.bytes.as_slice() != self.expected {
                return Err(denied());
            }
            path_call(
                self.path,
                Parent::Root,
                Some(DETACHED_ARCHIVE_NAME),
                g,
                |p, g| {
                    let (current, id) = checked_file(p, false)?;
                    let held = self.archive.metadata().map_err(io)?;
                    let meta = current.metadata().map_err(io)?;
                    if id != self.archive_id
                        || FileId::from(&held) != id
                        || held.nlink() != 1
                        || held.len() != n
                        || meta.len() != n
                        || held.mode() & 0o777 != 0o400
                        || meta.mode() & 0o777 != 0o400
                    {
                        return Err(denied());
                    }
                    let mut offset = 0u64;
                    let mut scratch = [0u8; 4096];
                    for part in self.bytes.as_slice().chunks(scratch.len()) {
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
                    let (again, id) = checked_file(p, false)?;
                    if id != self.archive_id
                        || again.metadata().map_err(io)?.len() != n
                        || again.metadata().map_err(io)?.mode() & 0o777 != 0o400
                    {
                        return Err(denied());
                    }
                    Ok(())
                },
            )?;
            self.recheck_namespace(g)
        })();
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    pub fn bytes(&self, g: &mut RequestGrant<'a>) -> Result<&[u8]> {
        self.recheck(g)?;
        Ok(self.bytes.as_slice())
    }
    fn owns_slice(&self, input: &[u8]) -> bool {
        if input.is_empty() {
            return false;
        }
        let source = self.bytes.as_slice();
        let Some(start) = (input.as_ptr() as usize).checked_sub(source.as_ptr() as usize) else {
            return false;
        };
        let Some(end) = start.checked_add(input.len()) else {
            return false;
        };
        source
            .get(start..end)
            .is_some_and(|actual| std::ptr::eq(actual, input))
    }
    /// No target member may originate from detached equal-byte backing. Native
    /// still owns canonical physical roles, exact order and semantic validity.
    pub fn materialize_readonly_layout<'s>(
        &'s self,
        path: &'s Path,
        roster: &'s [RestoreLayoutMember<'s>],
        lineage: AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ReadonlyRestoreLayout<'s, 's, 'p, 'a>> {
        if !self.lineage.matches_grant(g) || !lineage.matches_grant(g) {
            return Err(denied());
        }
        for entry in roster {
            g.consume_work(1)?;
            if !self.owns_slice(entry.bytes) {
                return Err(denied());
            }
        }
        ReadonlyLayoutSource::Archive(self).materialize(
            path,
            roster,
            lineage,
            g,
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            None,
        )
    }
    #[allow(clippy::result_large_err)]
    pub fn try_release_checked(
        self,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<Result<()>, Self> {
        if !self.lineage.matches_grant(g) {
            return Err(self);
        }
        let verified = self.recheck(g);
        drop(self.archive);
        let settlement = self.bytes.into_charged().release_checked();
        let unlock = self.anchor.unlock().map_err(io);
        Ok(verified.and(settlement).and(unlock))
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        match self.try_release_checked(g) {
            Ok(result) => result,
            Err(original) => {
                let mut bytes = original.bytes.into_charged();
                bytes.retain_unresolved();
                Err(denied())
            }
        }
    }
}
#[cfg(all(test, feature = "d1c-process-crash-verify"))]
fn interrupt_detached_archive_fixture(selected: Option<u8>, step: u8) {
    if selected == Some(step) {
        std::process::exit(77);
    }
}
enum ReadonlyLayoutSource<'s, 'r, 'p, 'a> {
    Fence {
        source: &'s Fence<'r, 'p>,
        witness: RootWitness,
    },
    Archive(&'s DetachedArchiveFixture<'p, 'a>),
}
impl<'a> ReadonlyLayoutSource<'_, '_, '_, 'a> {
    fn path(&self) -> &Path {
        match self {
            Self::Fence { source, .. } => source.root.path,
            Self::Archive(source) => source.path,
        }
    }
    fn origin(&self) -> FileId {
        match self {
            Self::Fence { source, .. } => source.root.parents[0],
            Self::Archive(source) => source.root_id,
        }
    }
    fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        match self {
            Self::Fence { source, witness } => source.recheck_read_retained(*witness, g),
            Self::Archive(source) => source.recheck(g),
        }
    }
}
struct ReadonlyLayoutNamespace<'s, 'r, 'p, 'a> {
    source: ReadonlyLayoutSource<'s, 'r, 'p, 'a>,
    source_parent: File,
    source_parent_id: FileId,
    path: &'s Path,
    containing: File,
    containing_id: FileId,
    dirs: [File; 4],
    ids: [FileId; 4],
    anchor: File,
    anchor_id: FileId,
}
impl<'a> ReadonlyLayoutNamespace<'_, '_, '_, 'a> {
    fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        self.source.recheck(g)?;
        let origin = self.source.origin();
        if stage_ancestors(self.source.path(), origin, g)? != self.source_parent_id
            || FileId::from(&self.source_parent.metadata().map_err(io)?) != self.source_parent_id
            || stage_ancestors(self.path, origin, g)? != self.containing_id
            || FileId::from(&self.containing.metadata().map_err(io)?) != self.containing_id
        {
            return Err(denied());
        }
        for role in [Parent::Root, Parent::Manifests, Parent::Data, Parent::Wal] {
            let i = role.index();
            let meta = self.dirs[i].metadata().map_err(io)?;
            if FileId::from(&meta) != self.ids[i] || meta.mode() & 0o777 != 0o700 {
                return Err(denied());
            }
            path_call(self.path, role, None, g, |p, _| {
                let current = check_dir(p, self.ids[i])?;
                if current.metadata().map_err(io)?.mode() & 0o777 != 0o700 {
                    return Err(denied());
                }
                Ok(())
            })?;
        }
        let held = self.anchor.metadata().map_err(io)?;
        if FileId::from(&held) != self.anchor_id
            || held.nlink() != 1
            || held.mode() & 0o777 != 0o600
        {
            return Err(denied());
        }
        path_call(self.path, Parent::Root, Some("lock"), g, |p, _| {
            let (current, id) = checked_file(p, false)?;
            if id != self.anchor_id || current.metadata().map_err(io)?.mode() & 0o777 != 0o600 {
                return Err(denied());
            }
            Ok(())
        })
    }
    fn member_checked(
        &self,
        name: Name<'_>,
        record: &ReadonlyLayoutMember<'_>,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let expected = record.bytes.as_slice();
        let length = units(expected.len())?;
        g.consume_work(length)?;
        path_call(self.path, name.parent(), Some(name.as_str()), g, |p, g| {
            let (current, id) = checked_file(p, false)?;
            let held = record.file.metadata().map_err(io)?;
            let current_meta = current.metadata().map_err(io)?;
            if id != record.id
                || FileId::from(&held) != record.id
                || held.nlink() != 1
                || held.len() != length
                || current_meta.len() != length
                || held.mode() & 0o777 != 0o600
                || current_meta.mode() & 0o777 != 0o600
            {
                return Err(denied());
            }
            let mut offset = 0u64;
            let mut scratch = [0u8; 4096];
            for part in expected.chunks(scratch.len()) {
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
            let (again, id) = checked_file(p, false)?;
            if id != record.id || again.metadata().map_err(io)?.len() != length {
                return Err(denied());
            }
            Ok(())
        })
    }
}
fn create_layout_dir(path: &Path, role: Parent, g: &mut RequestGrant<'_>) -> Result<File> {
    path_call(path, role, None, g, |p, _| {
        let mut builder = DirBuilder::new();
        builder.mode(0o700);
        builder.create(p).map_err(io)?;
        let meta = fs::symlink_metadata(p).map_err(io)?;
        if meta.mode() & 0o777 != 0o700 {
            return Err(denied());
        }
        let dir = check_dir(p, FileId::from(&meta))?;
        dir.sync_all().map_err(io)?;
        Ok(dir)
    })
}
/// Actual fresh selected-only read-only inspection namespace. The exact
/// source fence and original input roster are borrowed for all observations.
/// Does not expose any FixtureRoot, Fence, ActiveWal, write/open or promotion.
/// The original source fence cannot be released while target is borrowed.
/// ```compile_fail
/// use samueldb_platform::{Fence, RestoreLayoutMember};
/// use samueldb_resource::{AttemptLineage, RequestGrant};
/// use std::path::Path;
/// fn early<'s,'r,'p,'a>(source:Fence<'r,'p>,path:&'s Path,roster:&'s[RestoreLayoutMember<'s>],lineage:AttemptLineage<'a>,g:&mut RequestGrant<'a>) {
///     let target=source.materialize_readonly_layout(path,roster,lineage,g).unwrap();
///     let witness=source.root_witness();
///     source.release_read_checked(witness,g).unwrap();
///     assert_eq!(target.member_count(),2);
/// }
/// ```
/// An inspection target cannot convert to an ordinary writer Fence.
/// ```compile_fail
/// use samueldb_platform::{Fence,ReadonlyRestoreLayout};
/// fn promote<'s,'r,'p,'a>(target:ReadonlyRestoreLayout<'s,'r,'p,'a>)->Fence<'r,'p> {
///     target.into()
/// }
/// ```
pub struct ReadonlyRestoreLayout<'s, 'r, 'p, 'a> {
    namespace: ReadonlyLayoutNamespace<'s, 'r, 'p, 'a>,
    roster: &'s [RestoreLayoutMember<'s>],
    counts: [u64; 4],
    member_count: u64,
    members: ChargedBuffer<'a, Vec<ReadonlyLayoutMember<'a>>>,
    lineage: AttemptLineage<'a>,
    failed: AtomicBool,
}
fn settle_layout_members(
    mut members: ChargedBuffer<'_, Vec<ReadonlyLayoutMember<'_>>>,
) -> Result<()> {
    let mut result = Ok(());
    while let Some(record) = members.swap_remove_owned(0) {
        drop(record.file);
        result = result.and(record.bytes.into_charged().release_checked());
    }
    result.and(members.release_checked())
}
impl<'r, 'p> Fence<'r, 'p> {
    /// Materialize an exact provider-named selected roster in one disjoint
    /// new private namespace, independently reread every member, retain the
    /// original source and fresh target locks. No ordinary writable open.
    pub fn materialize_readonly_layout<'s, 'a>(
        &'s self,
        path: &'s Path,
        roster: &'s [RestoreLayoutMember<'s>],
        lineage: AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<ReadonlyRestoreLayout<'s, 'r, 'p, 'a>> {
        self.materialize_readonly_layout_inner(
            path,
            roster,
            lineage,
            g,
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            None,
        )
    }
    fn materialize_readonly_layout_inner<'s, 'a>(
        &'s self,
        path: &'s Path,
        roster: &'s [RestoreLayoutMember<'s>],
        lineage: AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        #[cfg(all(test, feature = "d1c-process-crash-verify"))] interrupt: Option<u8>,
    ) -> Result<ReadonlyRestoreLayout<'s, 'r, 'p, 'a>> {
        ReadonlyLayoutSource::Fence {
            source: self,
            witness: self.root_witness(),
        }
        .materialize(
            path,
            roster,
            lineage,
            g,
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            interrupt,
        )
    }
}
impl<'s, 'r, 'p, 'a> ReadonlyLayoutSource<'s, 'r, 'p, 'a> {
    fn materialize(
        self,
        path: &'s Path,
        roster: &'s [RestoreLayoutMember<'s>],
        lineage: AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
        #[cfg(all(test, feature = "d1c-process-crash-verify"))] interrupt: Option<u8>,
    ) -> Result<ReadonlyRestoreLayout<'s, 'r, 'p, 'a>> {
        if !lineage.matches_grant(g) {
            return Err(denied());
        }
        self.recheck(g)?;
        let origin = self.origin();
        let source_parent_id = stage_ancestors(self.path(), origin, g)?;
        let source_parent = check_dir(self.path().parent().ok_or_else(denied)?, source_parent_id)?;
        let containing_id = stage_ancestors(path, origin, g)?;
        if containing_id.dev != origin.dev {
            return Err(denied());
        }
        let containing = check_dir(path.parent().ok_or_else(denied)?, containing_id)?;
        prove_absent(path)?;
        let mut counts = [4u64, 0, 0, 0]; // actual root anchor + three fixed dirs
        let mut meta = false;
        let mut current = false;
        for (index, entry) in roster.iter().enumerate() {
            let name = entry.name.name()?;
            g.check_input_bytes(units(entry.bytes.len())?)?;
            match entry.name {
                RestoreLayoutName::StoreMeta => {
                    if meta {
                        return Err(denied());
                    }
                    meta = true;
                }
                RestoreLayoutName::Current(_) => {
                    if current {
                        return Err(denied());
                    }
                    current = true;
                }
                RestoreLayoutName::Member(_) => {}
            }
            for old in &roster[..index] {
                g.consume_work(1)?;
                if old.name.name()? == name {
                    return Err(denied());
                }
            }
            counts[name.parent().index()] = counts[name.parent().index()]
                .checked_add(1)
                .ok_or_else(overflow)?;
        }
        if !meta || !current {
            return Err(denied());
        }
        let member_count = units(roster.len())?;
        let mut members = g.try_retained_vector(member_count)?;
        let initialized = (|| {
            let root = create_layout_dir(path, Parent::Root, g)?;
            let (anchor, anchor_id) = path_call(path, Parent::Root, Some("lock"), g, |p, _| {
                let file = exclusive(p)?;
                lock(&file)?;
                file.sync_all().map_err(io)?;
                let id = FileId::from(&file.metadata().map_err(io)?);
                Ok((file, id))
            })?;
            let dirs = [
                root,
                create_layout_dir(path, Parent::Manifests, g)?,
                create_layout_dir(path, Parent::Data, g)?,
                create_layout_dir(path, Parent::Wal, g)?,
            ];
            let mut ids = [origin; 4];
            for (index, dir) in dirs.iter().enumerate() {
                let id = FileId::from(&dir.metadata().map_err(io)?);
                if id.dev != origin.dev || id == origin {
                    return Err(denied());
                }
                ids[index] = id;
            }
            dirs[0].sync_all().map_err(io)?;
            containing.sync_all().map_err(io)?;
            let namespace = ReadonlyLayoutNamespace {
                source: self,
                source_parent,
                source_parent_id,
                path,
                containing,
                containing_id,
                dirs,
                ids,
                anchor,
                anchor_id,
            };
            namespace.recheck(g)?;
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            interrupt_readonly_layout_fixture(interrupt, 1);
            for entry in roster {
                let name = entry.name.name()?;
                let count = units(entry.bytes.len())?;
                let mut bytes = ByteBuffer::allocate(g, count, false)?;
                let written = (|| {
                    namespace.recheck(g)?;
                    let (file, id) =
                        path_call(path, name.parent(), Some(name.as_str()), g, |p, g| {
                            prove_absent(p)?;
                            let mut file = exclusive(p)?;
                            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                            if interrupt == Some(2) && entry.name == RestoreLayoutName::StoreMeta {
                                write_all_checked(
                                    &mut file,
                                    &entry.bytes[..entry.bytes.len() / 2],
                                    g,
                                )?;
                                interrupt_readonly_layout_fixture(interrupt, 2);
                            }
                            write_all_checked(&mut file, entry.bytes, g)?;
                            file.sync_all().map_err(io)?;
                            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                            if entry.name == RestoreLayoutName::StoreMeta {
                                interrupt_readonly_layout_fixture(interrupt, 3);
                            }
                            let id = FileId::from(&file.metadata().map_err(io)?);
                            let (reader, observed) = checked_file(p, false)?;
                            if observed != id || reader.metadata().map_err(io)?.len() != count {
                                return Err(denied());
                            }
                            // Retain only the independently opened read-only handle.
                            drop(file);
                            Ok((reader, id))
                        })?;
                    namespace.dirs[name.parent().index()]
                        .sync_all()
                        .map_err(io)?;
                    #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                    if units(members.as_slice().len())?.checked_add(1) == Some(member_count) {
                        interrupt_readonly_layout_fixture(interrupt, 4);
                    }
                    for _ in 0..count {
                        bytes.try_push(0)?;
                    }
                    g.consume_work(count)?;
                    file.read_exact_at(bytes.as_mut_slice(), 0).map_err(io)?;
                    if bytes.as_slice() != entry.bytes {
                        return Err(denied());
                    }
                    namespace.recheck(g)?;
                    Ok((file, id))
                })();
                let (file, id) = match written {
                    Ok(value) => value,
                    Err(e) => {
                        bytes.into_charged().release_checked()?;
                        return Err(e);
                    }
                };
                let record = ReadonlyLayoutMember { file, id, bytes };
                if let Err(e) = namespace.member_checked(name, &record, g) {
                    record.bytes.into_charged().release_checked()?;
                    return Err(e);
                }
                if let Err(record) = members.try_push_owned(record) {
                    record.bytes.into_charged().release_checked()?;
                    return Err(overflow());
                }
            }
            namespace.dirs[0].sync_all().map_err(io)?;
            namespace.containing.sync_all().map_err(io)?;
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            interrupt_readonly_layout_fixture(interrupt, 5);
            Ok(namespace)
        })();
        let namespace = match initialized {
            Ok(value) => value,
            Err(_) => {
                settle_layout_members(members)?;
                return Err(unresolved());
            }
        };
        let layout = ReadonlyRestoreLayout {
            namespace,
            roster,
            counts,
            member_count,
            members,
            lineage,
            failed: AtomicBool::new(false),
        };
        if layout.recheck(g).is_err() {
            let _ = layout.release_checked(g);
            return Err(unresolved());
        }
        Ok(layout)
    }
}
#[cfg(all(test, feature = "d1c-process-crash-verify"))]
fn interrupt_readonly_layout_fixture(selected: Option<u8>, step: u8) {
    if selected == Some(step) {
        std::process::exit(76);
    }
}
impl<'a> ReadonlyRestoreLayout<'_, '_, '_, 'a> {
    pub fn member_count(&self) -> u64 {
        self.member_count
    }
    pub fn member(&self, index: u64) -> Option<&[u8]> {
        self.members
            .as_slice()
            .get(usize::try_from(index).ok()?)
            .map(|record| record.bytes.as_slice())
    }
    pub fn name(&self, index: u64) -> Option<RestoreLayoutName<'_>> {
        self.roster
            .get(usize::try_from(index).ok()?)
            .map(|entry| entry.name)
    }
    /// Independent fresh actual target read, not the retained first copy.
    /// Owner comparison may retain two distinct charged outputs concurrently.
    pub fn read_member(&self, index: u64, g: &mut RequestGrant<'a>) -> Result<ByteBuffer<'a>> {
        if !self.lineage.matches_grant(g) {
            return Err(denied());
        }
        let record = self
            .members
            .as_slice()
            .get(usize::try_from(index).map_err(|_| overflow())?)
            .ok_or_else(denied)?;
        let name = self
            .roster
            .get(usize::try_from(index).map_err(|_| overflow())?)
            .ok_or_else(denied)?
            .name
            .name()?;
        self.recheck(g)?;
        let count = units(record.bytes.len())?;
        let mut output = ByteBuffer::allocate(g, count, false)?;
        let result = (|| {
            for _ in 0..count {
                output.try_push(0)?;
            }
            g.consume_work(count)?;
            record
                .file
                .read_exact_at(output.as_mut_slice(), 0)
                .map_err(io)?;
            if output.as_slice() != record.bytes.as_slice() {
                return Err(denied());
            }
            self.namespace.member_checked(name, record, g)?;
            self.recheck(g)
        })();
        if let Err(e) = result {
            self.failed.store(true, Ordering::Release);
            output.into_charged().release_checked()?;
            return Err(e);
        }
        Ok(output)
    }
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.lineage.matches_grant(g) || self.failed.load(Ordering::Acquire) {
            return Err(denied());
        }
        let result = (|| {
            self.namespace.recheck(g)?;
            if self.members.as_slice().len() != self.roster.len() {
                return Err(denied());
            }
            for role in [Parent::Root, Parent::Manifests, Parent::Data, Parent::Wal] {
                path_call(self.namespace.path, role, None, g, |p, g| {
                    let mut count = 0u64;
                    for item in fs::read_dir(p).map_err(io)? {
                        g.consume_work(1)?;
                        item.map_err(io)?;
                        count = count.checked_add(1).ok_or_else(overflow)?;
                        if count > self.counts[role.index()] {
                            return Err(denied());
                        }
                    }
                    if count != self.counts[role.index()] {
                        return Err(denied());
                    }
                    Ok(())
                })?;
            }
            for (entry, record) in self.roster.iter().zip(self.members.as_slice()) {
                if entry.bytes != record.bytes.as_slice() {
                    return Err(denied());
                }
                self.namespace
                    .member_checked(entry.name.name()?, record, g)?;
            }
            self.namespace.recheck(g)
        })();
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    #[allow(clippy::result_large_err)]
    pub fn try_release_checked(
        self,
        g: &mut RequestGrant<'a>,
    ) -> core::result::Result<Result<()>, Self> {
        if !self.lineage.matches_grant(g) {
            return Err(self);
        }
        let verified = self.recheck(g);
        let settlement = settle_layout_members(self.members);
        let unlock = self.namespace.anchor.unlock().map_err(io);
        Ok(verified.and(settlement).and(unlock))
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        match self.try_release_checked(g) {
            Ok(result) => result,
            Err(mut original) => {
                while let Some(record) = original.members.swap_remove_owned(0) {
                    let mut charged = record.bytes.into_charged();
                    charged.retain_unresolved();
                }
                original.members.retain_unresolved();
                Err(denied())
            }
        }
    }
}
/// Local fixture root identity only. The fixed domain and actual dev/inode
/// do not provide production identity, durability or rollback protection.
#[cfg(feature = "relocation-authority-fixture")]
fn relocation_identity(id: FileId) -> [u8; 32] {
    let mut bytes = [0; 32];
    bytes[..16].copy_from_slice(b"SDB-FIXTURE-ROOT");
    bytes[16..24].copy_from_slice(&id.dev.to_be_bytes());
    bytes[24..].copy_from_slice(&id.ino.to_be_bytes());
    bytes
}

/// Actual pre-provisioned database root identity retained independently of
/// any writer fence. Does not create a writer, grant or permanent exclusion.
#[cfg(feature = "relocation-authority-fixture")]
pub struct AuthorityEndpoint<'p> {
    path: &'p Path,
    parent: File,
    parent_id: FileId,
    root: File,
    id: FileId,
    parents: [FileId; 4],
    anchor: FileId,
    scope: FixtureScope,
}
#[cfg(feature = "relocation-authority-fixture")]
impl AuthorityEndpoint<'_> {
    pub fn root_identity(&self) -> [u8; 32] {
        relocation_identity(self.id)
    }
    fn matches(&self, witness: RootWitness) -> bool {
        self.id == witness.root
            && self.scope.provider == witness.provider
            && self.scope.qualification_generation == witness.qualification
    }
    fn recheck(&self, g: &mut RequestGrant<'_>) -> Result<()> {
        if checked_ancestors(self.path, None, g)? != self.parent_id
            || FileId::from(&self.parent.metadata().map_err(io)?) != self.parent_id
            || FileId::from(&self.root.metadata().map_err(io)?) != self.id
        {
            return Err(denied());
        }
        for role in [Parent::Root, Parent::Manifests, Parent::Data, Parent::Wal] {
            path_call(self.path, role, None, g, |p, _| {
                check_dir(p, self.parents[role.index()]).map(drop)
            })?;
        }
        path_call(self.path, Parent::Root, Some("lock"), g, |p, _| {
            let (_, id) = checked_file(p, false)?;
            if id != self.anchor {
                return Err(denied());
            }
            Ok(())
        })
    }
    fn same_original(&self, other: &Self) -> bool {
        self.path == other.path
            && self.parent_id == other.parent_id
            && self.id == other.id
            && self.parents == other.parents
            && self.anchor == other.anchor
            && self.scope == other.scope
    }
    fn lock_endpoint(&self, g: &mut RequestGrant<'_>) -> Result<File> {
        self.recheck(g)?;
        path_call(self.path, Parent::Root, Some("lock"), g, |p, _| {
            let (file, id) = checked_file(p, true)?;
            if id != self.anchor {
                return Err(denied());
            }
            lock(&file)?;
            Ok(file)
        })
    }
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'p> FixtureRoot<'p> {
    pub fn authority_endpoint(&self, g: &mut RequestGrant<'_>) -> Result<AuthorityEndpoint<'p>> {
        if self.poisoned {
            return Err(unresolved());
        }
        let parent_id = checked_ancestors(self.path, None, g)?;
        let parent = check_dir(self.path.parent().ok_or_else(denied)?, parent_id)?;
        let root = check_dir(self.path, self.parents[0])?;
        let endpoint = AuthorityEndpoint {
            path: self.path,
            parent,
            parent_id,
            root,
            id: self.parents[0],
            parents: self.parents,
            anchor: self.anchor,
            scope: self.scope,
        };
        endpoint.recheck(g)?;
        Ok(endpoint)
    }
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'r, 'p> Fence<'r, 'p> {
    pub fn relocation_root_identity(&self) -> [u8; 32] {
        relocation_identity(self.root.parents[0])
    }
    pub fn authority_endpoint(&self, g: &mut RequestGrant<'_>) -> Result<AuthorityEndpoint<'p>> {
        self.live(g)?;
        self.root.authority_endpoint(g)
    }
    /// Capture independently retained complete original source physical cut
    /// while exact original live fence has no pending effect. The retained
    /// object does not borrow or unlock the fence; semantic drain is separate.
    pub fn capture_original_cut<'e, 'a>(
        &self,
        roster: &'e [RestoreLayoutMember<'e>],
        g: &mut RequestGrant<'a>,
    ) -> Result<LocalAuthoritySourceWitness<'e, 'p, 'a>> {
        let original = self.root_witness();
        self.recheck_read_retained(original, g)?;
        let endpoint = self.authority_endpoint(g)?;
        let cut = AuthorityEndpointCut::capture(&endpoint, roster, g)?;
        if let Err(e) = self.recheck_read_retained(original, g) {
            cut.members.release_checked()?;
            return Err(e);
        }
        Ok(LocalAuthoritySourceWitness {
            endpoint,
            original,
            cut,
            failed: AtomicBool::new(false),
        })
    }
}

#[cfg(feature = "relocation-authority-fixture")]
const AUTHORITY_PENDING: &str = "authority-pending";
#[cfg(feature = "relocation-authority-fixture")]
const AUTHORITY_RECORD_MAGIC: &[u8; 8] = b"SDBAJL01";
#[cfg(feature = "relocation-authority-fixture")]
fn authority_record_name(generation: u64) -> [u8; 30] {
    let mut name = *b"authority-00000000000000000000";
    let mut value = generation;
    for byte in name[10..].iter_mut().rev() {
        *byte = b'0' + (value % 10) as u8;
        value /= 10;
    }
    name
}
#[cfg(feature = "relocation-authority-fixture")]
fn authority_parse_name(name: &[u8]) -> Result<u64> {
    if name.len() != 30 || &name[..10] != b"authority-" {
        return Err(denied());
    }
    let mut value = 0u64;
    for &byte in &name[10..] {
        if !byte.is_ascii_digit() {
            return Err(denied());
        }
        value = value
            .checked_mul(10)
            .and_then(|v| v.checked_add(u64::from(byte - b'0')))
            .ok_or_else(overflow)?;
    }
    Ok(value)
}
#[cfg(feature = "relocation-authority-fixture")]
struct AuthorityRecord<'a> {
    generation: u64,
    id: FileId,
    file: File,
    payload: ByteBuffer<'a>,
}
#[cfg(feature = "relocation-authority-fixture")]
impl AuthorityRecord<'_> {
    fn release_checked(self) -> Result<()> {
        drop(self.file);
        self.payload.into_charged().release_checked()
    }
}

/// Independent third-root immutable local journal. Scope is a closed,
/// cooperative, single-host mechanics fixture, NOT independently qualified
/// external authority. No existing path may become a journal by adoption.
#[cfg(feature = "relocation-authority-fixture")]
pub struct LocalAuthorityJournal<'p, 'a> {
    path: &'p Path,
    parent: File,
    parent_id: FileId,
    root: File,
    root_id: FileId,
    anchor_id: FileId,
    source: AuthorityEndpoint<'p>,
    target: AuthorityEndpoint<'p>,
    initial_generation: u64,
    initial_bytes: &'p [u8],
    initial_id: FileId,
    initial: AuthorityRecord<'a>,
    // Remember the exact last observed original record identity. Local
    // knowledge rejects a replaced/older observation; not durable freshness.
    last_seen: std::sync::Mutex<(u64, FileId)>,
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'p, 'a> LocalAuthorityJournal<'p, 'a> {
    pub fn provision(
        path: &'p Path,
        source: AuthorityEndpoint<'p>,
        target: AuthorityEndpoint<'p>,
        initial_generation: u64,
        initial_bytes: &'p [u8],
        lineage: AttemptLineage<'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if !lineage.matches_grant(g)
            || initial_generation == 0
            || initial_bytes.is_empty()
            || source.id == target.id
            || source.scope != target.scope
        {
            return Err(denied());
        }
        source.recheck(g)?;
        target.recheck(g)?;
        checked_ancestors(source.path, Some(target.id), g)?;
        checked_ancestors(target.path, Some(source.id), g)?;
        let parent_id = checked_ancestors(path, Some(source.id), g)?;
        if checked_ancestors(path, Some(target.id), g)? != parent_id {
            return Err(denied());
        }
        let parent = check_dir(path.parent().ok_or_else(denied)?, parent_id)?;
        g.check_input_bytes(units(initial_bytes.len())?)?;
        prove_absent(path)?;
        let root = create_layout_dir(path, Parent::Root, g)?;
        let root_id = FileId::from(&root.metadata().map_err(io)?);
        let (anchor, anchor_id) = path_call(path, Parent::Root, Some("lock"), g, |p, _| {
            let file = exclusive(p)?;
            lock(&file)?;
            file.sync_all().map_err(io)?;
            let id = FileId::from(&file.metadata().map_err(io)?);
            Ok((file, id))
        })?;
        let id = write_authority_record(
            path,
            &root,
            &parent,
            initial_generation,
            (&[], None),
            initial_bytes,
            g,
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            None,
        )?;
        let initial = read_authority_record(path, initial_generation, (&[], None), g)?;
        if initial.id != id || initial.payload.as_slice() != initial_bytes {
            initial.release_checked()?;
            return Err(unresolved());
        }
        let journal = Self {
            path,
            parent,
            parent_id,
            root,
            root_id,
            anchor_id,
            source,
            target,
            initial_generation,
            initial_bytes,
            initial_id: id,
            initial,
            last_seen: std::sync::Mutex::new((initial_generation, id)),
        };
        let record = journal.scan_current(g)?;
        let valid = record.generation == initial_generation
            && record.payload.as_slice() == initial_bytes
            && record.id == id;
        record.release_checked()?;
        if !valid {
            return Err(unresolved());
        }
        anchor.unlock().map_err(io)?;
        Ok(journal)
    }
    pub fn source_identity(&self) -> [u8; 32] {
        self.source.root_identity()
    }
    pub fn target_identity(&self) -> [u8; 32] {
        self.target.root_identity()
    }
    fn recheck_namespace(&self, g: &mut RequestGrant<'_>) -> Result<()> {
        self.source.recheck(g)?;
        self.target.recheck(g)?;
        if checked_ancestors(self.source.path, Some(self.root_id), g)? != self.source.parent_id
            || checked_ancestors(self.target.path, Some(self.root_id), g)? != self.target.parent_id
            || checked_ancestors(self.path, Some(self.source.id), g)? != self.parent_id
            || checked_ancestors(self.path, Some(self.target.id), g)? != self.parent_id
            || FileId::from(&self.parent.metadata().map_err(io)?) != self.parent_id
            || FileId::from(&self.root.metadata().map_err(io)?) != self.root_id
        {
            return Err(denied());
        }
        check_dir(self.path, self.root_id)?;
        path_call(self.path, Parent::Root, Some("lock"), g, |p, _| {
            let (_, id) = checked_file(p, false)?;
            if id != self.anchor_id {
                return Err(denied());
            }
            Ok(())
        })
    }
    fn scan_current(&self, g: &mut RequestGrant<'a>) -> Result<AuthorityRecord<'a>> {
        self.scan_with_witness(None, g)
    }
    fn scan_with_witness(
        &self,
        witness: Option<&LocalAuthorityWitness<'_, 'p, 'a>>,
        g: &mut RequestGrant<'a>,
    ) -> Result<AuthorityRecord<'a>> {
        if !self.initial.payload.same_ledger(g) {
            return Err(denied());
        }
        self.recheck_namespace(g)?;
        let mut max = self.initial_generation;
        let mut count = 0u64;
        for item in fs::read_dir(self.path).map_err(io)? {
            g.consume_work(1)?;
            let name = item.map_err(io)?.file_name();
            if name.as_bytes() == b"lock" {
                continue;
            }
            let generation = authority_parse_name(name.as_bytes())?;
            if generation < self.initial_generation {
                return Err(denied());
            }
            max = max.max(generation);
            count = count.checked_add(1).ok_or_else(overflow)?;
        }
        if max
            .checked_sub(self.initial_generation)
            .and_then(|n| n.checked_add(1))
            != Some(count)
        {
            return Err(denied());
        }
        let known = *self.last_seen.lock().map_err(|_| unresolved())?;
        if max < known.0 || witness.is_some_and(|w| max < w.generation) {
            return Err(denied());
        }
        let mut previous: Option<AuthorityRecord<'a>> = None;
        let result = (|| {
            let mut generation = self.initial_generation;
            loop {
                let payload = previous.as_ref().map_or((&[][..], None), |record| {
                    (record.payload.as_slice(), Some(record.id))
                });
                let record = read_authority_record(self.path, generation, payload, g)?;
                if (generation == self.initial_generation
                    && (record.id != self.initial_id
                        || record.payload.as_slice() != self.initial_bytes))
                    || (generation == known.0 && record.id != known.1)
                {
                    record.release_checked()?;
                    return Err(denied());
                }
                if let Some(w) = witness.filter(|w| generation == w.generation) {
                    if let Err(e) = w.matches_record(&record, g) {
                        record.release_checked()?;
                        return Err(e);
                    }
                }
                if let Some(old) = previous.take() {
                    if let Err(e) = old.release_checked() {
                        record.release_checked()?;
                        return Err(e);
                    }
                }
                previous = Some(record);
                if generation == max {
                    break;
                }
                generation = generation.checked_add(1).ok_or_else(overflow)?;
            }
            self.recheck_namespace(g)
        })();
        if let Err(e) = result {
            if let Some(old) = previous.take() {
                old.release_checked()?;
            }
            return Err(e);
        }
        previous.ok_or_else(denied)
    }
    /// Acquire the actual process-shared third-root lock and compare the full
    /// expected current semantic record. A wrong expected record never opens
    /// a writer. Reacquiring after loss resolves only exact original bytes.
    pub fn acquire<'v>(
        &'v self,
        expected_generation: u64,
        expected: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<LocalAuthorityGuard<'v, 'p, 'a>> {
        let lock_file = self.lock_current(g)?;
        let record = self.scan_current(g)?;
        if record.generation != expected_generation || record.payload.as_slice() != expected {
            record.release_checked()?;
            return Err(denied());
        }
        *self.last_seen.lock().map_err(|_| unresolved())? = (record.generation, record.id);
        Ok(LocalAuthorityGuard {
            journal: self,
            lock_file,
            record,
            failed: AtomicBool::new(false),
        })
    }
    fn lock_current(&self, g: &mut RequestGrant<'a>) -> Result<File> {
        if !self.initial.payload.same_ledger(g) {
            return Err(denied());
        }
        self.recheck_namespace(g)?;
        path_call(self.path, Parent::Root, Some("lock"), g, |p, _| {
            let (file, id) = checked_file(p, true)?;
            if id != self.anchor_id {
                return Err(denied());
            }
            lock(&file)?;
            Ok(file)
        })
    }
    /// Historical exact-record observation, even after later complete records.
    /// Returns no current guard, no inferred semantic outcome, and no writer.
    /// Only a witness retained by this original live journal can qualify.
    pub fn resolve_historical(
        &self,
        witness: &LocalAuthorityWitness<'_, 'p, 'a>,
        expected_generation: u64,
        expected: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !core::ptr::eq(self, witness.journal)
            || !witness.envelope.same_ledger(g)
            || witness.failed.load(Ordering::Acquire)
            || expected_generation != witness.generation
            || expected != witness.payload()
        {
            return Err(denied());
        }
        // A contender refusal before obtaining the actual lock is not evidence
        // of changed historical state; do not invalidate the retained witness.
        let lock_file = self.lock_current(g)?;
        let result = (|| {
            let record = self.scan_with_witness(Some(witness), g)?;
            let update = self
                .last_seen
                .lock()
                .map(|mut seen| *seen = (record.generation, record.id))
                .map_err(|_| unresolved());
            let settlement = record.release_checked();
            update.and(settlement)?;
            self.recheck_namespace(g)?;
            lock_file.unlock().map_err(io)
        })();
        if result.is_err() {
            witness.failed.store(true, Ordering::Release);
        }
        result
    }
    /// Inert local same-operation resolution: not semantic success, only a
    /// matching complete current exact record under the original process lock.
    pub fn resolve<'v>(
        &'v self,
        generation: u64,
        expected: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<LocalAuthorityGuard<'v, 'p, 'a>> {
        self.acquire(generation, expected, g)
    }
    /// Consume only retained local fixture bookkeeping. No writer authority.
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.initial.payload.same_ledger(g) {
            let mut bytes = self.initial.payload.into_charged();
            bytes.retain_unresolved();
            return Err(denied());
        }
        let result = self.recheck_namespace(g);
        result.and(self.initial.release_checked())
    }
}

/// Actual local lock and original observed record retained through effect.
/// Typed Registry/Security owners must qualify assigned phase/endpoint;
/// Platform does not infer permitted write direction from opaque bytes.
#[cfg(feature = "relocation-authority-fixture")]
pub struct LocalAuthorityGuard<'v, 'p, 'a> {
    journal: &'v LocalAuthorityJournal<'p, 'a>,
    lock_file: File,
    record: AuthorityRecord<'a>,
    failed: AtomicBool,
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'v, 'p, 'a> LocalAuthorityGuard<'v, 'p, 'a> {
    pub fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        self.record.payload.same_ledger(g)
    }
    /// Retain independent original descriptor identity and the exact entire
    /// immutable envelope, including predecessor identity and payload.
    pub fn retain_witness(
        &self,
        g: &mut RequestGrant<'a>,
    ) -> Result<LocalAuthorityWitness<'v, 'p, 'a>> {
        self.recheck(g)?;
        let original = &self.record;
        let file = original.file.try_clone().map_err(io)?;
        let meta = file.metadata().map_err(io)?;
        if FileId::from(&meta) != original.id || meta.mode() & 0o777 != 0o400 || meta.nlink() != 1 {
            return Err(denied());
        }
        let length = meta.len();
        let payload_len = original.payload.as_slice().len();
        let payload_offset = usize::try_from(length)
            .map_err(|_| overflow())?
            .checked_sub(payload_len)
            .ok_or_else(denied)?;
        if payload_offset < 48 {
            return Err(denied());
        }
        g.check_input_bytes(length)?;
        g.consume_work(length)?;
        let mut envelope = ByteBuffer::allocate(g, length, false)?;
        let storage = (|| {
            for _ in 0..length {
                envelope.try_push(0)?;
            }
            file.read_exact_at(envelope.as_mut_slice(), 0).map_err(io)?;
            if envelope.as_slice()[payload_offset..] != *original.payload.as_slice() {
                return Err(denied());
            }
            Ok(())
        })();
        if let Err(e) = storage {
            envelope.into_charged().release_checked()?;
            return Err(e);
        }
        let witness = LocalAuthorityWitness {
            journal: self.journal,
            generation: original.generation,
            id: original.id,
            file,
            envelope,
            payload_offset,
            failed: AtomicBool::new(false),
        };
        let result = self
            .journal
            .scan_with_witness(Some(&witness), g)
            .and_then(|current| {
                let valid = current.id == original.id
                    && current.generation == original.generation
                    && current.payload.as_slice() == original.payload.as_slice();
                current.release_checked()?;
                if valid {
                    Ok(())
                } else {
                    Err(denied())
                }
            });
        if let Err(e) = result {
            witness.release_checked(g)?;
            return Err(e);
        }
        Ok(witness)
    }
    pub fn generation(&self) -> u64 {
        self.record.generation
    }
    pub fn bytes(&self) -> &[u8] {
        self.record.payload.as_slice()
    }
    pub fn source_identity(&self) -> [u8; 32] {
        self.journal.source_identity()
    }
    pub fn target_identity(&self) -> [u8; 32] {
        self.journal.target_identity()
    }
    pub fn matches_source(&self, witness: RootWitness) -> bool {
        self.journal.source.matches(witness)
    }
    pub fn matches_target(&self, witness: RootWitness) -> bool {
        self.journal.target.matches(witness)
    }
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        let original = &self.record;
        if !original.payload.same_ledger(g) || self.failed.load(Ordering::Acquire) {
            return Err(denied());
        }
        let result = (|| {
            if FileId::from(&self.lock_file.metadata().map_err(io)?) != self.journal.anchor_id {
                return Err(denied());
            }
            let record = self.journal.scan_current(g)?;
            let valid = record.id == original.id
                && record.generation == original.generation
                && record.payload.as_slice() == original.payload.as_slice()
                && FileId::from(&original.file.metadata().map_err(io)?) == original.id;
            record.release_checked()?;
            if !valid {
                return Err(denied());
            }
            Ok(())
        })();
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    pub fn recheck_effect_root(
        &self,
        fence: &Fence<'_, '_>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.matches_source(fence.root_witness()) && !self.matches_target(fence.root_witness())
        {
            return Err(denied());
        }
        if !self.same_ledger(g) {
            return Err(denied());
        }
        let result = (|| {
            self.recheck(g)?;
            fence.live(g)?;
            for role in [Parent::Root, Parent::Manifests, Parent::Data, Parent::Wal] {
                fence.parent(role, g)?;
            }
            fence.live(g)
        })();
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    /// Reacquire transient original source-only read custody under this
    /// current actual authority lock. No fresh FixtureRoot or writer Fence.
    pub fn recheck_source_cut(
        &self,
        witness: &LocalAuthoritySourceWitness<'_, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        witness.check_binding(self, g)?;
        if let Err(e) = self.recheck(g) {
            witness.failed.store(true, Ordering::Release);
            return Err(e);
        }
        let source_lock = match self.journal.source.lock_endpoint(g) {
            Ok(file) => file,
            Err(e) => {
                if e.code() != ErrorCode::Busy {
                    witness.failed.store(true, Ordering::Release);
                    self.failed.store(true, Ordering::Release);
                }
                return Err(e);
            }
        };
        let check = self.recheck_source_cut_locked(witness, &source_lock, g);
        let unlock = source_lock.unlock().map_err(io);
        let result = check.and(unlock);
        if result.is_err() {
            witness.failed.store(true, Ordering::Release);
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    fn recheck_source_cut_locked(
        &self,
        witness: &LocalAuthoritySourceWitness<'_, 'p, 'a>,
        source_lock: &File,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        witness.check_binding(self, g)?;
        let result = (|| {
            self.recheck(g)?;
            let meta = source_lock.metadata().map_err(io)?;
            if FileId::from(&meta) != self.journal.source.anchor || meta.nlink() != 1 {
                return Err(denied());
            }
            witness.cut.recheck(&witness.endpoint, g)?;
            self.journal.source.recheck(g)?;
            self.recheck(g)
        })();
        if result.is_err() {
            witness.failed.store(true, Ordering::Release);
            self.failed.store(true, Ordering::Release);
        }
        result
    }
    /// Acquire both exact original cooperative endpoint locks while retaining
    /// the third-root journal guard. This cannot attest historical writer drain.
    pub fn acquire_quiescence<'q>(
        &'q mut self,
        g: &mut RequestGrant<'a>,
    ) -> Result<LocalAuthorityQuiescence<'q, 'v, 'p, 'a>> {
        self.recheck(g)?;
        let source_lock = self.journal.source.lock_endpoint(g)?;
        let target_lock = match self.journal.target.lock_endpoint(g) {
            Ok(file) => file,
            Err(e) => {
                if source_lock.unlock().is_err() {
                    self.failed.store(true, Ordering::Release);
                    return Err(unresolved());
                }
                return Err(e);
            }
        };
        let scope = LocalAuthorityQuiescence {
            guard: self,
            source_lock,
            target_lock,
            settled: false,
        };
        scope.recheck(g)?;
        Ok(scope)
    }
    pub fn compare_append(
        &mut self,
        expected_generation: u64,
        expected: &[u8],
        next_generation: u64,
        next: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.compare_append_inner(
            expected_generation,
            expected,
            next_generation,
            next,
            g,
            #[cfg(all(test, feature = "d1c-process-crash-verify"))]
            None,
        )
    }
    fn compare_append_inner(
        &mut self,
        expected_generation: u64,
        expected: &[u8],
        next_generation: u64,
        next: &[u8],
        g: &mut RequestGrant<'a>,
        #[cfg(all(test, feature = "d1c-process-crash-verify"))] interrupt: Option<u8>,
    ) -> Result<()> {
        let original = &self.record;
        if !original.payload.same_ledger(g)
            || expected_generation != original.generation
            || expected != original.payload.as_slice()
            || original.generation.checked_add(1) != Some(next_generation)
            || next.is_empty()
        {
            return Err(denied());
        }
        g.check_input_bytes(units(next.len())?)?;
        self.recheck(g)?;
        let result = (|| {
            let id = write_authority_record(
                self.journal.path,
                &self.journal.root,
                &self.journal.parent,
                next_generation,
                (expected, Some(self.record.id)),
                next,
                g,
                #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                interrupt,
            )?;
            let record = self.journal.scan_current(g)?;
            if record.id != id
                || record.generation != next_generation
                || record.payload.as_slice() != next
            {
                record.release_checked()?;
                return Err(unresolved());
            }
            let old = std::mem::replace(&mut self.record, record);
            old.release_checked()?;
            *self.journal.last_seen.lock().map_err(|_| unresolved())? = (next_generation, id);
            self.recheck(g)
        })();
        if result.is_err() {
            self.failed.store(true, Ordering::Release);
            return Err(unresolved());
        }
        Ok(())
    }
    pub fn release_checked(self, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.record.payload.same_ledger(g) {
            let mut bytes = self.record.payload.into_charged();
            bytes.retain_unresolved();
            return Err(denied());
        }
        let result = self.recheck(g);
        let settlement = self.record.release_checked();
        let unlock = self.lock_file.unlock().map_err(io);
        result.and(settlement).and(unlock)
    }
}
/// Exclusive cooperative local endpoint exclusion, not durable drain or
/// permission. Borrowing the exact current guard prohibits ordinary current
/// append/release while this scope is held. It exposes no endpoint writer.
///
/// ```compile_fail
/// use samueldb_platform::LocalAuthorityQuiescence;
/// fn cannot_extract<'q,'v,'p,'a>(scope: LocalAuthorityQuiescence<'q,'v,'p,'a>)
///     -> samueldb_platform::LocalAuthorityGuard<'v,'p,'a> {
///     scope
/// }
/// ```
#[cfg(feature = "relocation-authority-fixture")]
pub struct LocalAuthorityQuiescence<'q, 'v, 'p, 'a> {
    guard: &'q mut LocalAuthorityGuard<'v, 'p, 'a>,
    source_lock: File,
    target_lock: File,
    settled: bool,
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'q, 'v, 'p, 'a> LocalAuthorityQuiescence<'q, 'v, 'p, 'a> {
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.guard.same_ledger(g) {
            return Err(denied());
        }
        let result = (|| {
            self.guard.recheck(g)?;
            for (held, endpoint) in [
                (&self.source_lock, &self.guard.journal.source),
                (&self.target_lock, &self.guard.journal.target),
            ] {
                let meta = held.metadata().map_err(io)?;
                if FileId::from(&meta) != endpoint.anchor || meta.nlink() != 1 {
                    return Err(denied());
                }
                endpoint.recheck(g)?;
            }
            Ok(())
        })();
        if result.is_err() {
            self.guard.failed.store(true, Ordering::Release);
        }
        result
    }
    /// Observe independently retained original source cut while both exact
    /// endpoint locks already remain held; no nested lock attempt.
    pub fn recheck_source_cut(
        &self,
        witness: &LocalAuthoritySourceWitness<'_, 'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        witness.check_binding(self.guard, g)?;
        let result = (|| {
            self.recheck(g)?;
            self.guard
                .recheck_source_cut_locked(witness, &self.source_lock, g)?;
            self.recheck(g)
        })();
        if result.is_err() {
            witness.failed.store(true, Ordering::Release);
        }
        result
    }
    /// Retain an exact complete source and target physical cut under all
    /// three original cooperative locks. Owner supplies semantic roster.
    pub fn capture_closed_cut<'c>(
        &'c mut self,
        source: &'c [RestoreLayoutMember<'c>],
        target: &'c [RestoreLayoutMember<'c>],
        g: &mut RequestGrant<'a>,
    ) -> Result<LocalAuthorityClosedCut<'c, 'q, 'v, 'p, 'a>> {
        self.recheck(g)?;
        let captured_source =
            match AuthorityEndpointCut::capture(&self.guard.journal.source, source, g) {
                Ok(value) => value,
                Err(e) => {
                    self.guard.failed.store(true, Ordering::Release);
                    return Err(e);
                }
            };
        let captured_target =
            match AuthorityEndpointCut::capture(&self.guard.journal.target, target, g) {
                Ok(value) => value,
                Err(e) => {
                    self.guard.failed.store(true, Ordering::Release);
                    captured_source.members.release_checked()?;
                    return Err(e);
                }
            };
        let mut cut = LocalAuthorityClosedCut {
            quiet: self,
            source: Some(captured_source),
            target: Some(captured_target),
            settled: false,
        };
        if let Err(e) = cut.recheck(g) {
            cut.settle_members(g)?;
            return Err(e);
        }
        Ok(cut)
    }
    /// Opaque append only; semantic owner must independently qualify phase,
    /// previous drain and original operation. No automatic phase inference.
    pub fn compare_append(
        &mut self,
        expected_generation: u64,
        expected: &[u8],
        next_generation: u64,
        next: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.recheck(g)?;
        self.guard
            .compare_append(expected_generation, expected, next_generation, next, g)?;
        self.recheck(g).map_err(|_| unresolved())
    }
    pub fn release_checked(mut self, g: &mut RequestGrant<'a>) -> Result<()> {
        let validation = self.recheck(g);
        let target = self.target_lock.unlock().map_err(io);
        let source = self.source_lock.unlock().map_err(io);
        let result = validation.and(target).and(source);
        self.settled = result.is_ok();
        result
    }
}
#[cfg(feature = "relocation-authority-fixture")]
impl Drop for LocalAuthorityQuiescence<'_, '_, '_, '_> {
    fn drop(&mut self) {
        if !self.settled {
            self.guard.failed.store(true, Ordering::Release);
        }
    }
}

#[cfg(feature = "relocation-authority-fixture")]
struct AuthorityCutMember {
    file: File,
    id: FileId,
    mode: u32,
}
// Checked temporary name index for exact closed-roster uniqueness. Use an
// explicit fallible heapsort: no implicit allocator and no unaccounted
// comparator work or fallible comparator hidden inside std sorting.
#[cfg(any(
    feature = "relocation-authority-fixture",
    feature = "d1c-process-crash-verify"
))]
fn authority_name_order(
    left: Name<'_>,
    right: Name<'_>,
    g: &mut RequestGrant<'_>,
) -> Result<core::cmp::Ordering> {
    g.consume_work(1)?;
    let role = left.parent().index().cmp(&right.parent().index());
    if role != core::cmp::Ordering::Equal {
        return Ok(role);
    }
    g.consume_work(units(left.as_str().len().min(right.as_str().len()))?)?;
    Ok(left.as_str().as_bytes().cmp(right.as_str().as_bytes()))
}
#[cfg(any(
    feature = "relocation-authority-fixture",
    feature = "d1c-process-crash-verify"
))]
fn authority_sift_names(
    keys: &mut [Name<'_>],
    mut root: usize,
    end: usize,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    while root < end / 2 {
        let mut child = root
            .checked_mul(2)
            .and_then(|v| v.checked_add(1))
            .ok_or_else(overflow)?;
        let right = child.checked_add(1).ok_or_else(overflow)?;
        if right < end
            && authority_name_order(keys[child], keys[right], g)? == core::cmp::Ordering::Less
        {
            child = right;
        }
        if authority_name_order(keys[root], keys[child], g)? != core::cmp::Ordering::Less {
            break;
        }
        g.consume_work(1)?;
        keys.swap(root, child);
        root = child;
    }
    Ok(())
}
#[cfg(any(
    feature = "relocation-authority-fixture",
    feature = "d1c-process-crash-verify"
))]
fn authority_sort_names(keys: &mut [Name<'_>], g: &mut RequestGrant<'_>) -> Result<()> {
    let length = keys.len();
    for root in (0..length / 2).rev() {
        authority_sift_names(keys, root, length, g)?;
    }
    for end in (1..length).rev() {
        g.consume_work(1)?;
        keys.swap(0, end);
        authority_sift_names(keys, 0, end, g)?;
    }
    Ok(())
}
#[cfg(feature = "relocation-authority-fixture")]
fn authority_roster_counts<'a>(
    roster: &[RestoreLayoutMember<'_>],
    g: &mut RequestGrant<'a>,
) -> Result<[u64; 4]> {
    let mut keys = g.try_retained_vector(units(roster.len())?)?;
    let result = (|| {
        let mut counts = [4u64, 0, 0, 0];
        for entry in roster {
            g.consume_work(1)?;
            let name = entry.name.name()?;
            g.check_input_bytes(units(entry.bytes.len())?)?;
            counts[name.parent().index()] = counts[name.parent().index()]
                .checked_add(1)
                .ok_or_else(overflow)?;
            keys.try_push_owned(name).map_err(|_| overflow())?;
        }
        authority_sort_names(keys.as_mut_slice(), g)?;
        for adjacent in keys.as_slice().windows(2) {
            if authority_name_order(adjacent[0], adjacent[1], g)? != core::cmp::Ordering::Less {
                return Err(denied());
            }
        }
        Ok(counts)
    })();
    keys.release_checked()?;
    result
}

#[cfg(feature = "relocation-authority-fixture")]
struct AuthorityEndpointCut<'c, 'a> {
    roster: &'c [RestoreLayoutMember<'c>],
    counts: [u64; 4],
    members: ChargedBuffer<'a, Vec<AuthorityCutMember>>,
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'c, 'a> AuthorityEndpointCut<'c, 'a> {
    fn capture(
        endpoint: &AuthorityEndpoint<'_>,
        roster: &'c [RestoreLayoutMember<'c>],
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        endpoint.recheck(g)?;
        let counts = authority_roster_counts(roster, g)?;
        let mut members = g.try_retained_vector(units(roster.len())?)?;
        let result = (|| {
            for entry in roster {
                let name = entry.name.name()?;
                let member = path_call(
                    endpoint.path,
                    name.parent(),
                    Some(name.as_str()),
                    g,
                    |p, _| {
                        let (file, id) = checked_file(p, false)?;
                        let mode = file.metadata().map_err(io)?.mode() & 0o777;
                        if mode != 0o600 && mode != 0o400 {
                            return Err(denied());
                        }
                        Ok(AuthorityCutMember { file, id, mode })
                    },
                )?;
                members.try_push_owned(member).map_err(|_| overflow())?;
            }
            Ok(())
        })();
        if let Err(e) = result {
            members.release_checked()?;
            return Err(e);
        }
        let cut = Self {
            roster,
            counts,
            members,
        };
        if let Err(e) = cut.recheck(endpoint, g) {
            cut.members.release_checked()?;
            return Err(e);
        }
        Ok(cut)
    }
    fn recheck(&self, endpoint: &AuthorityEndpoint<'_>, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.members.same_ledger(g) || self.roster.len() != self.members.as_slice().len() {
            return Err(denied());
        }
        endpoint.recheck(g)?;
        for role in [Parent::Root, Parent::Manifests, Parent::Data, Parent::Wal] {
            path_call(endpoint.path, role, None, g, |p, g| {
                let mut count = 0u64;
                for entry in fs::read_dir(p).map_err(io)? {
                    g.consume_work(1)?;
                    entry.map_err(io)?;
                    count = count.checked_add(1).ok_or_else(overflow)?;
                    if count > self.counts[role.index()] {
                        return Err(denied());
                    }
                }
                if count != self.counts[role.index()] {
                    return Err(denied());
                }
                Ok(())
            })?;
        }
        for (entry, member) in self.roster.iter().zip(self.members.as_slice()) {
            let name = entry.name.name()?;
            let length = units(entry.bytes.len())?;
            g.check_input_bytes(length)?;
            path_call(
                endpoint.path,
                name.parent(),
                Some(name.as_str()),
                g,
                |p, g| {
                    let (current, id) = checked_file(p, false)?;
                    if id != member.id {
                        return Err(denied());
                    }
                    for file in [&member.file, &current] {
                        let meta = file.metadata().map_err(io)?;
                        if FileId::from(&meta) != member.id
                            || meta.nlink() != 1
                            || meta.len() != length
                            || meta.mode() & 0o777 != member.mode
                        {
                            return Err(denied());
                        }
                        g.consume_work(length)?;
                        let mut offset = 0u64;
                        let mut scratch = [0u8; 4096];
                        for part in entry.bytes.chunks(scratch.len()) {
                            g.consume_work(1)?;
                            file.read_exact_at(&mut scratch[..part.len()], offset)
                                .map_err(io)?;
                            if &scratch[..part.len()] != part {
                                return Err(denied());
                            }
                            offset = offset
                                .checked_add(units(part.len())?)
                                .ok_or_else(overflow)?;
                        }
                    }
                    let (again, id) = checked_file(p, false)?;
                    let meta = again.metadata().map_err(io)?;
                    if id != member.id || meta.len() != length || meta.mode() & 0o777 != member.mode
                    {
                        return Err(denied());
                    }
                    Ok(())
                },
            )?;
        }
        endpoint.recheck(g)
    }
}

/// Original independent complete source physical cut witness. Does not
/// borrow the original fence, hold a writer lock or prove semantic drain.
/// ```compile_fail
/// use samueldb_platform::{LocalAuthoritySourceWitness, Fence};
/// fn no_reopen<'e,'p,'a>(w: LocalAuthoritySourceWitness<'e,'p,'a>) -> Fence<'e,'p> {w}
/// ```
#[cfg(feature = "relocation-authority-fixture")]
pub struct LocalAuthoritySourceWitness<'e, 'p, 'a> {
    endpoint: AuthorityEndpoint<'p>,
    original: RootWitness,
    cut: AuthorityEndpointCut<'e, 'a>,
    failed: AtomicBool,
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'a> LocalAuthoritySourceWitness<'_, '_, 'a> {
    fn check_binding(
        &self,
        guard: &LocalAuthorityGuard<'_, '_, 'a>,
        g: &RequestGrant<'a>,
    ) -> Result<()> {
        if self.failed.load(Ordering::Acquire)
            || !self.cut.members.same_ledger(g)
            || !guard.same_ledger(g)
            || !guard.journal.source.same_original(&self.endpoint)
            || !guard.journal.source.matches(self.original)
        {
            return Err(denied());
        }
        Ok(())
    }
    pub fn release_checked(mut self, g: &RequestGrant<'a>) -> Result<()> {
        if !self.cut.members.same_ledger(g) {
            self.cut.members.retain_unresolved();
            return Err(denied());
        }
        self.cut.members.release_checked()
    }
}

/// Complete original physical cut observation under dual-endpoint quiescence.
/// Retains only read-only descriptors and borrowed expected bytes; no writer,
/// replay, durable authority, or semantic closure proof.
/// ```compile_fail
/// use samueldb_platform::{LocalAuthorityClosedCut, LocalAuthorityQuiescence};
/// fn no_conversion<'c,'q,'v,'p,'a>(cut: LocalAuthorityClosedCut<'c,'q,'v,'p,'a>)
///     -> LocalAuthorityQuiescence<'q,'v,'p,'a> { cut }
/// ```
#[cfg(feature = "relocation-authority-fixture")]
pub struct LocalAuthorityClosedCut<'c, 'q, 'v, 'p, 'a> {
    quiet: &'c mut LocalAuthorityQuiescence<'q, 'v, 'p, 'a>,
    source: Option<AuthorityEndpointCut<'c, 'a>>,
    target: Option<AuthorityEndpointCut<'c, 'a>>,
    settled: bool,
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'a> LocalAuthorityClosedCut<'_, '_, '_, '_, 'a> {
    pub fn recheck(&self, g: &mut RequestGrant<'a>) -> Result<()> {
        if !self.quiet.guard.same_ledger(g) {
            return Err(denied());
        }
        let result = (|| {
            self.quiet.recheck(g)?;
            let journal = self.quiet.guard.journal;
            self.source
                .as_ref()
                .ok_or_else(denied)?
                .recheck(&journal.source, g)?;
            self.target
                .as_ref()
                .ok_or_else(denied)?
                .recheck(&journal.target, g)?;
            self.quiet.recheck(g)
        })();
        if result.is_err() {
            self.quiet.guard.failed.store(true, Ordering::Release);
        }
        result
    }
    pub fn compare_append(
        &mut self,
        expected_generation: u64,
        expected: &[u8],
        next_generation: u64,
        next: &[u8],
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        self.recheck(g)?;
        self.quiet
            .compare_append(expected_generation, expected, next_generation, next, g)?;
        self.recheck(g).map_err(|_| unresolved())
    }
    fn settle_members(&mut self, g: &RequestGrant<'a>) -> Result<()> {
        let mut result = Ok(());
        for cut in [self.source.take(), self.target.take()]
            .into_iter()
            .flatten()
        {
            let mut members = cut.members;
            if !members.same_ledger(g) {
                members.retain_unresolved();
                result = result.and(Err(denied()));
            } else {
                result = result.and(members.release_checked());
            }
        }
        result
    }
    pub fn release_checked(mut self, g: &mut RequestGrant<'a>) -> Result<()> {
        let validation = self.recheck(g);
        let result = self.settle_members(g).and(validation);
        self.settled = result.is_ok();
        result
    }
}
#[cfg(feature = "relocation-authority-fixture")]
impl Drop for LocalAuthorityClosedCut<'_, '_, '_, '_, '_> {
    fn drop(&mut self) {
        if !self.settled {
            self.quiet.guard.failed.store(true, Ordering::Release);
        }
    }
}

/// Move-only original local journal observation. It is not a current guard
/// and may outlive a single guard but never the original journal. No adoption,
/// authorization, durable receipt, or semantic transition follows.
///
/// ```compile_fail
/// use samueldb_platform::{LocalAuthorityWitness, LocalAuthorityGuard};
/// fn cannot_write<'v,'p,'a>(w: LocalAuthorityWitness<'v,'p,'a>) -> LocalAuthorityGuard<'v,'p,'a> {
///     w
/// }
/// ```
#[cfg(feature = "relocation-authority-fixture")]
pub struct LocalAuthorityWitness<'v, 'p, 'a> {
    journal: &'v LocalAuthorityJournal<'p, 'a>,
    generation: u64,
    id: FileId,
    file: File,
    envelope: ByteBuffer<'a>,
    payload_offset: usize,
    failed: AtomicBool,
}
#[cfg(feature = "relocation-authority-fixture")]
impl<'a> LocalAuthorityWitness<'_, '_, 'a> {
    fn payload(&self) -> &[u8] {
        &self.envelope.as_slice()[self.payload_offset..]
    }
    fn matches_record(&self, record: &AuthorityRecord<'a>, g: &mut RequestGrant<'a>) -> Result<()> {
        if self.generation != record.generation
            || self.id != record.id
            || self.payload() != record.payload.as_slice()
        {
            return Err(denied());
        }
        let length = units(self.envelope.as_slice().len())?;
        for file in [&self.file, &record.file] {
            let meta = file.metadata().map_err(io)?;
            if FileId::from(&meta) != self.id
                || meta.nlink() != 1
                || meta.mode() & 0o777 != 0o400
                || meta.len() != length
            {
                return Err(denied());
            }
            g.consume_work(length)?;
            let mut scratch = [0u8; 4096];
            let mut offset = 0u64;
            for part in self.envelope.as_slice().chunks(scratch.len()) {
                g.consume_work(1)?;
                file.read_exact_at(&mut scratch[..part.len()], offset)
                    .map_err(io)?;
                if &scratch[..part.len()] != part {
                    return Err(denied());
                }
                offset = offset
                    .checked_add(units(part.len())?)
                    .ok_or_else(overflow)?;
            }
        }
        Ok(())
    }
    pub fn release_checked(self, g: &RequestGrant<'a>) -> Result<()> {
        if !self.envelope.same_ledger(g) {
            let mut bytes = self.envelope.into_charged();
            bytes.retain_unresolved();
            return Err(denied());
        }
        drop(self.file);
        self.envelope.into_charged().release_checked()
    }
}

#[cfg(feature = "relocation-authority-fixture")]
#[cfg_attr(
    all(test, feature = "d1c-process-crash-verify"),
    allow(clippy::too_many_arguments)
)] // private test-only interruption selector
fn write_authority_record(
    path: &Path,
    root: &File,
    parent: &File,
    generation: u64,
    previous: (&[u8], Option<FileId>),
    payload: &[u8],
    g: &mut RequestGrant<'_>,
    #[cfg(all(test, feature = "d1c-process-crash-verify"))] interrupt: Option<u8>,
) -> Result<FileId> {
    let name = authority_record_name(generation);
    let name = std::str::from_utf8(&name).map_err(|_| invalid())?;
    let mut header = [0u8; 48];
    header[..8].copy_from_slice(AUTHORITY_RECORD_MAGIC);
    header[8..16].copy_from_slice(&generation.to_le_bytes());
    header[16..24].copy_from_slice(&units(previous.0.len())?.to_le_bytes());
    header[24..32].copy_from_slice(&units(payload.len())?.to_le_bytes());
    if let Some(id) = previous.1 {
        header[32..40].copy_from_slice(&id.dev.to_le_bytes());
        header[40..48].copy_from_slice(&id.ino.to_le_bytes());
    }
    let n = 48u64
        .checked_add(units(previous.0.len())?)
        .and_then(|v| v.checked_add(units(payload.len()).ok()?))
        .ok_or_else(overflow)?;
    path_call(
        path,
        Parent::Root,
        Some(AUTHORITY_PENDING),
        g,
        |pending, g| {
            path_call(path, Parent::Root, Some(name), g, |final_path, g| {
                prove_absent(pending)?;
                prove_absent(final_path)?;
                let mut file = exclusive(pending)?;
                #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                if interrupt == Some(1) {
                    write_all_checked(&mut file, &header[..8], g)?;
                    interrupt_authority_fixture(interrupt, 1);
                }
                write_all_checked(&mut file, &header, g)?;
                write_all_checked(&mut file, previous.0, g)?;
                write_all_checked(&mut file, payload, g)?;
                file.set_permissions(fs::Permissions::from_mode(0o400))
                    .map_err(io)?;
                file.sync_all().map_err(io)?;
                root.sync_all().map_err(io)?;
                let meta = file.metadata().map_err(io)?;
                let id = FileId::from(&meta);
                if meta.len() != n || meta.nlink() != 1 {
                    return Err(unresolved());
                }
                let (reader, reader_id) = checked_file(pending, false)?;
                if reader_id != id {
                    return Err(unresolved());
                }
                let mut offset = 0u64;
                let mut scratch = [0u8; 4096];
                g.consume_work(n)?;
                for expected in [&header[..], previous.0, payload] {
                    for part in expected.chunks(scratch.len()) {
                        g.consume_work(1)?;
                        reader
                            .read_exact_at(&mut scratch[..part.len()], offset)
                            .map_err(io)?;
                        if &scratch[..part.len()] != part {
                            return Err(unresolved());
                        }
                        offset = offset
                            .checked_add(units(part.len())?)
                            .ok_or_else(overflow)?;
                    }
                }
                #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                interrupt_authority_fixture(interrupt, 2);
                fs::hard_link(pending, final_path).map_err(io)?;
                #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                interrupt_authority_fixture(interrupt, 3);
                for p in [pending, final_path] {
                    let m = fs::symlink_metadata(p).map_err(io)?;
                    if FileId::from(&m) != id
                        || m.nlink() != 2
                        || m.len() != n
                        || !m.file_type().is_file()
                    {
                        return Err(unresolved());
                    }
                }
                root.sync_all().map_err(io)?;
                let m = fs::symlink_metadata(pending).map_err(io)?;
                if FileId::from(&m) != id || m.nlink() != 2 {
                    return Err(unresolved());
                }
                fs::remove_file(pending).map_err(io)?;
                file.sync_all().map_err(io)?;
                root.sync_all().map_err(io)?;
                parent.sync_all().map_err(io)?;
                #[cfg(all(test, feature = "d1c-process-crash-verify"))]
                interrupt_authority_fixture(interrupt, 4);
                let (observed, observed_id) = checked_file(final_path, false)?;
                if observed_id != id || observed.metadata().map_err(io)?.len() != n {
                    return Err(unresolved());
                }
                Ok(id)
            })
        },
    )
}
#[cfg(all(test, feature = "d1c-process-crash-verify"))]
#[cfg(feature = "relocation-authority-fixture")]
fn interrupt_authority_fixture(selected: Option<u8>, step: u8) {
    if selected == Some(step) {
        std::process::exit(78);
    }
}
#[cfg(feature = "relocation-authority-fixture")]
fn read_authority_record<'a>(
    path: &Path,
    generation: u64,
    previous: (&[u8], Option<FileId>),
    g: &mut RequestGrant<'a>,
) -> Result<AuthorityRecord<'a>> {
    let name = authority_record_name(generation);
    let name = std::str::from_utf8(&name).map_err(|_| invalid())?;
    path_call(path, Parent::Root, Some(name), g, |p, g| {
        let (file, id) = checked_file(p, false)?;
        let meta = file.metadata().map_err(io)?;
        if meta.mode() & 0o777 != 0o400 || meta.len() < 48 {
            return Err(denied());
        }
        let mut header = [0u8; 48];
        g.consume_work(48)?;
        file.read_exact_at(&mut header, 0).map_err(io)?;
        if &header[..8] != AUTHORITY_RECORD_MAGIC
            || u64::from_le_bytes(header[8..16].try_into().map_err(|_| invalid())?) != generation
        {
            return Err(denied());
        }
        let prior = u64::from_le_bytes(header[16..24].try_into().map_err(|_| invalid())?);
        let length = u64::from_le_bytes(header[24..32].try_into().map_err(|_| invalid())?);
        let previous_id = FileId {
            dev: u64::from_le_bytes(header[32..40].try_into().map_err(|_| invalid())?),
            ino: u64::from_le_bytes(header[40..48].try_into().map_err(|_| invalid())?),
        };
        if previous_id != previous.1.unwrap_or(FileId { dev: 0, ino: 0 })
            || prior != units(previous.0.len())?
            || length == 0
            || 48u64.checked_add(prior).and_then(|n| n.checked_add(length)) != Some(meta.len())
        {
            return Err(denied());
        }
        g.check_input_bytes(length)?;
        g.consume_work(prior.checked_add(length).ok_or_else(overflow)?)?;
        let mut offset = 48u64;
        let mut scratch = [0u8; 4096];
        for part in previous.0.chunks(scratch.len()) {
            g.consume_work(1)?;
            file.read_exact_at(&mut scratch[..part.len()], offset)
                .map_err(io)?;
            if &scratch[..part.len()] != part {
                return Err(denied());
            }
            offset = offset
                .checked_add(units(part.len())?)
                .ok_or_else(overflow)?;
        }
        let mut payload = ByteBuffer::allocate(g, length, false)?;
        let result = (|| {
            for _ in 0..length {
                payload.try_push(0)?;
            }
            file.read_exact_at(payload.as_mut_slice(), offset)
                .map_err(io)?;
            let (again, again_id) = checked_file(p, false)?;
            if again_id != id || again.metadata().map_err(io)?.len() != meta.len() {
                return Err(denied());
            }
            Ok(())
        })();
        if let Err(e) = result {
            payload.into_charged().release_checked()?;
            return Err(e);
        }
        Ok(AuthorityRecord {
            generation,
            id,
            file,
            payload,
        })
    })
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
    fn restore_candidate_marker_exact_original_no_overwrite_and_readback() {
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
            .stage_fresh_destination(&dest.0, 2, lineage, &mut g)
            .unwrap();
        stage.write_member(0, b"first", &mut g).unwrap();
        stage.write_member(1, b"second", &mut g).unwrap();
        let readback = stage.capture_readback(&mut g).unwrap();
        let observed = [readback.member(0).unwrap(), readback.member(1).unwrap()];
        let copied = b"first";
        assert!(readback
            .publish_candidate_marker(&[copied, observed[1]], b"marker", &mut g)
            .is_err());
        assert!(readback
            .publish_candidate_marker(&observed, b"marker", &mut foreign)
            .is_err());
        assert!(!dest.0.join(CANDIDATE_MARKER).exists());
        assert!(!dest.0.join(CANDIDATE_PENDING).exists());
        let receipt = readback
            .publish_candidate_marker(&observed, b"marker", &mut g)
            .unwrap();
        assert_eq!(receipt.bytes(), b"marker");
        assert_eq!(fs::read(dest.0.join(CANDIDATE_MARKER)).unwrap(), b"marker");
        assert_eq!(
            fs::metadata(dest.0.join(CANDIDATE_MARKER)).unwrap().nlink(),
            1
        );
        assert!(!dest.0.join(CANDIDATE_PENDING).exists());
        assert!(readback
            .publish_candidate_marker(&observed, b"overwrite", &mut g)
            .is_err());
        readback.recheck(&mut g).unwrap();
        readback.finish_checked(&mut g).unwrap();
        stage.release_checked(&mut g).unwrap();
        assert!(fence
            .stage_fresh_destination(&dest.0, 2, lineage, &mut g)
            .is_err());
        assert_eq!(fs::read(dest.0.join(CANDIDATE_MARKER)).unwrap(), b"marker");
        drop(fence);
        g.release_checked().unwrap();
        owner.release_checked().unwrap();
        foreign.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn restore_candidate_marker_refuses_existing_changed_and_alias_marker() {
        for mode in 0..4 {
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
            stage.write_member(0, b"exact", &mut g).unwrap();
            let readback = stage.capture_readback(&mut g).unwrap();
            let observed = [readback.member(0).unwrap()];
            let ready = dest.0.join(CANDIDATE_MARKER);
            if mode == 0 {
                fs::write(&ready, b"old").unwrap();
                assert!(readback
                    .publish_candidate_marker(&observed, b"marker", &mut g)
                    .is_err());
                assert_eq!(fs::read(&ready).unwrap(), b"old");
            } else {
                let receipt = readback
                    .publish_candidate_marker(&observed, b"marker", &mut g)
                    .unwrap();
                assert_eq!(receipt.bytes(), b"marker");
                match mode {
                    1 => {
                        fs::write(&ready, b"wrong!").unwrap();
                        assert!(readback.recheck(&mut g).is_err());
                        fs::write(&ready, b"marker").unwrap();
                    }
                    2 => {
                        fs::rename(&ready, dest.0.join("moved-marker")).unwrap();
                        fs::write(&ready, b"marker").unwrap();
                    }
                    _ => {
                        fs::hard_link(&ready, dest.0.join(CANDIDATE_PENDING)).unwrap();
                    }
                }
                assert!(readback.recheck(&mut g).is_err());
            }
            assert!(readback.finish_checked(&mut g).is_err());
            assert!(stage.release_checked(&mut g).is_err());
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn restore_candidate_marker_bounded_failed_submission_never_retries() {
        let marker = [b'z'; 64];
        let mut saw_pending = false;
        let mut saw_ready = false;
        for work in (500..11000).step_by(250) {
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
            stage.write_member(0, b"exact", &mut g).unwrap();
            let readback = stage.capture_readback(&mut g).unwrap();
            let observed = [readback.member(0).unwrap()];
            let mut limited = g
                .split(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, 2000)
                        .with(Dimension::RetainedBytes, 2000)
                        .with(Dimension::InputBytes, 64)
                        .with(Dimension::WorkUnits, work),
                )
                .unwrap();
            let published = readback.publish_candidate_marker(&observed, &marker, &mut limited);
            limited.release_checked().unwrap();
            if let Ok(receipt) = published {
                assert_eq!(receipt.bytes(), marker);
                readback.finish_checked(&mut g).unwrap();
                stage.release_checked(&mut g).unwrap();
            } else {
                let pending = dest.0.join(CANDIDATE_PENDING);
                let ready = dest.0.join(CANDIDATE_MARKER);
                if ready.exists() || pending.exists() {
                    saw_ready |= ready.exists();
                    saw_pending |= pending.exists();
                    let before_ready = fs::read(&ready).ok();
                    let before_pending = fs::read(&pending).ok();
                    if let Some(data) = &before_ready {
                        assert_eq!(data.as_slice(), marker);
                    }
                    if let Some(data) = &before_pending {
                        assert!(marker.starts_with(data));
                    }
                    assert!(readback
                        .publish_candidate_marker(&observed, b"retry", &mut g)
                        .is_err());
                    assert!(readback.finish_checked(&mut g).is_err());
                    assert!(stage.release_checked(&mut g).is_err());
                    assert_eq!(fs::read(&ready).ok(), before_ready);
                    assert_eq!(fs::read(&pending).ok(), before_pending);
                } else {
                    readback.discard_checked().unwrap();
                    assert!(stage.release_checked(&mut g).is_err());
                }
            }
            assert_eq!(
                fs::read(dest.0.join("member-00000000000000000000")).unwrap(),
                b"exact"
            );
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
        assert!(saw_pending && saw_ready);
    }

    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    #[ignore = "private child invoked only by real controller"]
    fn marker_process_interruption_child() {
        let Some(src) = std::env::var_os("SAMUELDB_MARKER_CHILD_SOURCE") else {
            panic!("missing child source")
        };
        let dest = std::env::var_os("SAMUELDB_MARKER_CHILD_TARGET").unwrap();
        let cut = std::env::var("SAMUELDB_MARKER_CHILD_CUT")
            .unwrap()
            .parse::<u8>()
            .unwrap();
        let src = Path::new(&src);
        let dest = Path::new(&dest);
        let ledger = ResourceLedger::new(bounds());
        let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(src, scope(), &mut owner).unwrap();
        let mut fence = root.acquire(&mut owner).unwrap();
        fence
            .create_immutable(
                Name::immutable(Parent::Data, "original").unwrap(),
                b"unchanged",
                &mut owner,
            )
            .unwrap();
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let mut stage = fence
            .stage_fresh_destination(dest, 1, lineage, &mut g)
            .unwrap();
        stage.write_member(0, b"exact", &mut g).unwrap();
        let readback = stage.capture_readback(&mut g).unwrap();
        let observed = [readback.member(0).unwrap()];
        let _ =
            readback.publish_marker_inner(&observed, b"candidate-marker-bytes", &mut g, Some(cut));
        panic!("actual process boundary not reached");
    }

    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    #[ignore = "separate serial real controller avoids inherited lock descriptors during concurrent fork/exec"]
    fn marker_real_process_interruption_preserves_inert_names_and_refuses_adoption() {
        let marker = b"candidate-marker-bytes";
        for cut in 1..=5 {
            let src = TestPath::new();
            let dest = TestPath::new();
            let successor = TestPath::new();
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "filesystem::tests::marker_process_interruption_child",
                ])
                .env("SAMUELDB_MARKER_CHILD_SOURCE", &src.0)
                .env("SAMUELDB_MARKER_CHILD_TARGET", &dest.0)
                .env("SAMUELDB_MARKER_CHILD_CUT", cut.to_string())
                .status()
                .unwrap();
            assert_eq!(status.code(), Some(75));
            let pending = dest.0.join(CANDIDATE_PENDING);
            let ready = dest.0.join(CANDIDATE_MARKER);
            if cut < 3 {
                assert!(!ready.exists());
                let expected = if cut == 1 {
                    &marker[..marker.len() / 2]
                } else {
                    marker.as_slice()
                };
                assert_eq!(fs::read(&pending).unwrap(), expected);
            } else {
                assert_eq!(fs::read(&ready).unwrap(), marker);
                if cut == 3 {
                    assert_eq!(fs::read(&pending).unwrap(), marker);
                    assert_eq!(fs::metadata(&ready).unwrap().nlink(), 2);
                    assert_eq!(
                        FileId::from(&fs::metadata(&ready).unwrap()),
                        FileId::from(&fs::metadata(&pending).unwrap())
                    );
                } else {
                    assert!(!pending.exists());
                    assert_eq!(fs::metadata(&ready).unwrap().nlink(), 1);
                }
            }
            assert_eq!(fs::read(src.0.join("data/original")).unwrap(), b"unchanged");
            assert_eq!(
                fs::read(dest.0.join("member-00000000000000000000")).unwrap(),
                b"exact"
            );
            let ledger = ResourceLedger::new(bounds());
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&successor.0, scope(), &mut owner).unwrap();
            let fence = root.acquire(&mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            assert!(fence
                .stage_fresh_destination(&dest.0, 1, lineage, &mut g)
                .is_err());
            if cut >= 3 {
                assert_eq!(fs::read(&ready).unwrap(), marker);
            }
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn candidate_marker_observation_consumes_only_original_marker_slice() {
        let marker = *b"exact candidate marker";
        let detached = marker;
        for mode in 0..2 {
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
            stage.write_member(0, b"original", &mut g).unwrap();
            let readback = stage.capture_readback(&mut g).unwrap();
            let observed = [readback.member(0).unwrap()];
            let marker_observation = readback
                .publish_candidate_marker(&observed, &marker, &mut g)
                .unwrap();
            if mode == 0 {
                assert_eq!(
                    marker_observation.into_actual_bytes(&marker).unwrap(),
                    marker
                );
                readback.finish_checked(&mut g).unwrap();
                stage.release_checked(&mut g).unwrap();
            } else {
                assert!(!std::ptr::eq(marker.as_slice(), detached.as_slice()));
                assert!(marker_observation.into_actual_bytes(&detached).is_err());
                readback.discard_checked().unwrap();
                assert!(stage.release_checked(&mut g).is_err());
            }
            assert_eq!(fs::read(dest.0.join(CANDIDATE_MARKER)).unwrap(), marker);
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn readonly_restore_shape_actual_selected_root_and_two_independent_readbacks() {
        let src = TestPath::new();
        let dest = TestPath::new();
        // Positive fixture allowance covers cumulative temporary path
        // reservations for two complete independent readbacks of every
        // member, including longer test-runner paths. Settled child
        // allocations do not replenish the original attempt envelope.
        let positive_bound = bounds()
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 2_000_000);
        let ledger = ResourceLedger::new(positive_bound);
        let mut owner = ledger.admit(Estimate::known(positive_bound)).unwrap();
        let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
        let fence = root.acquire(&mut owner).unwrap();
        let witness = fence.root_witness();
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let roster = [
            RestoreLayoutMember {
                name: RestoreLayoutName::StoreMeta,
                bytes: b"meta",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Current(Slot::B),
                bytes: b"selected",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Member(
                    Name::immutable(Parent::Manifests, "manifest-7").unwrap(),
                ),
                bytes: b"manifest",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Member(
                    Name::immutable(Parent::Data, "segment-8").unwrap(),
                ),
                bytes: b"data",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Member(Name::immutable(Parent::Wal, "wal-9").unwrap()),
                bytes: b"header",
            },
        ];
        let target = fence
            .materialize_readonly_layout(&dest.0, &roster, lineage, &mut g)
            .unwrap();
        assert_eq!(target.member_count(), 5);
        assert_eq!(target.name(1), Some(RestoreLayoutName::Current(Slot::B)));
        assert!(!dest.0.join("CURRENT.A").exists());
        assert!(!dest.0.join("candidate-ready").exists());
        assert_eq!(fs::read(dest.0.join("CURRENT.B")).unwrap(), b"selected");
        assert_eq!(
            fs::read(dest.0.join("manifests/manifest-7")).unwrap(),
            b"manifest"
        );
        let source_contender = OpenOptions::new()
            .read(true)
            .write(true)
            .open(src.0.join("lock"))
            .unwrap();
        let target_contender = OpenOptions::new()
            .read(true)
            .write(true)
            .open(dest.0.join("lock"))
            .unwrap();
        for (index, item) in roster.iter().enumerate() {
            let index = u64::try_from(index).unwrap();
            let first = target.read_member(index, &mut g).unwrap();
            let second = target.read_member(index, &mut g).unwrap();
            assert_eq!(first.as_slice(), item.bytes);
            assert_eq!(second.as_slice(), item.bytes);
            assert!(!std::ptr::eq(first.as_slice(), second.as_slice()));
            assert!(!std::ptr::eq(
                first.as_slice(),
                target.member(index).unwrap()
            ));
            assert!(matches!(
                source_contender.try_lock(),
                Err(TryLockError::WouldBlock)
            ));
            assert!(matches!(
                target_contender.try_lock(),
                Err(TryLockError::WouldBlock)
            ));
            first.into_charged().release_checked().unwrap();
            second.into_charged().release_checked().unwrap();
        }
        target.recheck(&mut g).unwrap();
        target.release_checked(&mut g).unwrap();
        target_contender.try_lock().unwrap();
        target_contender.unlock().unwrap();
        assert!(FixtureRoot::provision(&dest.0, scope(), &mut g).is_err());
        assert!(fence
            .materialize_readonly_layout(&dest.0, &roster, lineage, &mut g)
            .is_err());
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
    fn readonly_restore_shape_refuses_wrong_roster_source_existing_and_alias() {
        let src = TestPath::new();
        let dest = TestPath::new();
        let existing = TestPath::new();
        fs::create_dir(&existing.0).unwrap();
        let ledger = ResourceLedger::new(bounds());
        let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
        let fence = root.acquire(&mut owner).unwrap();
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let roster = [
            RestoreLayoutMember {
                name: RestoreLayoutName::StoreMeta,
                bytes: b"meta",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Current(Slot::A),
                bytes: b"selected",
            },
        ];
        assert!(fence
            .materialize_readonly_layout(&src.0, &roster, lineage, &mut g)
            .is_err());
        assert!(fence
            .materialize_readonly_layout(&src.0.join("nested"), &roster, lineage, &mut g)
            .is_err());
        assert!(fence
            .materialize_readonly_layout(&existing.0, &roster, lineage, &mut g)
            .is_err());
        let alias = existing.0.join("alias");
        std::os::unix::fs::symlink(&src.0, &alias).unwrap();
        assert!(fence
            .materialize_readonly_layout(&alias.join("nested"), &roster, lineage, &mut g)
            .is_err());
        assert!(!src.0.join("nested").exists());
        assert!(fence
            .materialize_readonly_layout(&dest.0, &roster[..1], lineage, &mut g)
            .is_err());
        let invalid = [
            RestoreLayoutMember {
                name: RestoreLayoutName::StoreMeta,
                bytes: b"meta",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Current(Slot::A),
                bytes: b"selected",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Current(Slot::B),
                bytes: b"other",
            },
        ];
        assert!(fence
            .materialize_readonly_layout(&dest.0, &invalid, lineage, &mut g)
            .is_err());
        let invalid = [
            RestoreLayoutMember {
                name: RestoreLayoutName::StoreMeta,
                bytes: b"meta",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Current(Slot::A),
                bytes: b"selected",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Member(Name::immutable(Parent::Root, "extra").unwrap()),
                bytes: b"fake",
            },
        ];
        assert!(fence
            .materialize_readonly_layout(&dest.0, &invalid, lineage, &mut g)
            .is_err());
        assert!(!dest.0.exists());
        drop(fence);
        g.release_checked().unwrap();
        owner.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn readonly_restore_shape_actual_mutation_alias_extra_opposite_and_foreign_refuse() {
        for mode in 0..6 {
            let src = TestPath::new();
            let dest = TestPath::new();
            let moved = TestPath::new();
            let ledger = ResourceLedger::new(bounds());
            let foreign_ledger = ResourceLedger::new(bounds());
            let mut foreign = foreign_ledger.admit(Estimate::known(bounds())).unwrap();
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let fence = root.acquire(&mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let roster = [
                RestoreLayoutMember {
                    name: RestoreLayoutName::StoreMeta,
                    bytes: b"meta",
                },
                RestoreLayoutMember {
                    name: RestoreLayoutName::Current(Slot::A),
                    bytes: b"selected",
                },
            ];
            let target = fence
                .materialize_readonly_layout(&dest.0, &roster, lineage, &mut g)
                .unwrap();
            let current = dest.0.join("CURRENT.A");
            match mode {
                0 => {
                    fs::write(&current, b"modified").unwrap();
                    assert!(target.recheck(&mut g).is_err());
                    fs::write(&current, b"selected").unwrap();
                }
                1 => {
                    fs::rename(&dest.0, &moved.0).unwrap();
                    fs::create_dir(&dest.0).unwrap();
                }
                2 => {
                    fs::rename(&current, dest.0.join("old-current")).unwrap();
                    fs::write(&current, b"selected").unwrap();
                }
                3 => {
                    fs::write(dest.0.join("CURRENT.B"), b"fabricated").unwrap();
                }
                4 => {
                    fs::hard_link(&current, moved.0.join("extra-link")).unwrap_err();
                    fs::hard_link(&current, dest.0.join("data/alias")).unwrap();
                }
                _ => {}
            }
            if mode == 5 {
                assert!(target.read_member(0, &mut foreign).is_err());
                let target = match target.try_release_checked(&mut foreign) {
                    Err(target) => target,
                    Ok(_) => panic!("foreign consumed target"),
                };
                target.recheck(&mut g).unwrap();
                target.release_checked(&mut g).unwrap();
            } else {
                assert!(target.recheck(&mut g).is_err());
                assert!(target.read_member(0, &mut g).is_err());
                assert!(target.release_checked(&mut g).is_err());
            }
            assert!(dest.0.exists());
            foreign.release_checked().unwrap();
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn readonly_restore_shape_partial_submission_never_adopts_existing_layout() {
        let data = [b'd'; 512];
        let roster = [
            RestoreLayoutMember {
                name: RestoreLayoutName::StoreMeta,
                bytes: b"meta",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Current(Slot::A),
                bytes: b"selected",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Member(Name::immutable(Parent::Data, "page").unwrap()),
                bytes: &data,
            },
        ];
        let mut saw_partial = false;
        let mut saw_complete_failure = false;
        for work in (500..18000).step_by(500) {
            let src = TestPath::new();
            let dest = TestPath::new();
            let ledger = ResourceLedger::new(bounds());
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let fence = root.acquire(&mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let mut limited = g
                .split(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, 5000)
                        .with(Dimension::RetainedBytes, 5000)
                        .with(Dimension::InputBytes, 1000)
                        .with(Dimension::WorkUnits, work),
                )
                .unwrap();
            match fence.materialize_readonly_layout(&dest.0, &roster, lineage, &mut limited) {
                Ok(target) => target.release_checked(&mut g).unwrap(),
                Err(_) => {
                    if dest.0.exists() {
                        let stored = fs::read(dest.0.join("data/page")).ok();
                        let meta = fs::read(dest.0.join("Store.meta")).ok();
                        if let Some(bytes) = &stored {
                            assert!(data.starts_with(bytes));
                            saw_complete_failure |= bytes.as_slice() == data;
                        }
                        if let Some(bytes) = &meta {
                            assert!(b"meta".starts_with(bytes));
                        }
                        saw_partial |= stored.as_ref().is_none_or(|bytes| bytes.as_slice() != data);
                        assert!(fence
                            .materialize_readonly_layout(&dest.0, &roster, lineage, &mut g)
                            .is_err());
                        assert!(FixtureRoot::provision(&dest.0, scope(), &mut g).is_err());
                        assert_eq!(fs::read(dest.0.join("data/page")).ok(), stored);
                        assert_eq!(fs::read(dest.0.join("Store.meta")).ok(), meta);
                    }
                }
            }
            limited.release_checked().unwrap();
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
        assert!(saw_partial && saw_complete_failure);
    }

    #[test]
    fn readonly_restore_shape_refuses_retained_target_parent_and_anchor_replacement() {
        for mode in 0..2 {
            let src = TestPath::new();
            let outer = TestPath::new();
            fs::create_dir(&outer.0).unwrap();
            let containing = outer.0.join("target-parent");
            fs::create_dir(&containing).unwrap();
            let original = outer.0.join("old-parent");
            let dest = containing.join("target");
            let ledger = ResourceLedger::new(bounds());
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let fence = root.acquire(&mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let roster = [
                RestoreLayoutMember {
                    name: RestoreLayoutName::StoreMeta,
                    bytes: b"meta",
                },
                RestoreLayoutMember {
                    name: RestoreLayoutName::Current(Slot::B),
                    bytes: b"selected",
                },
            ];
            let target = fence
                .materialize_readonly_layout(&dest, &roster, lineage, &mut g)
                .unwrap();
            if mode == 0 {
                fs::rename(&containing, &original).unwrap();
                fs::create_dir(&containing).unwrap();
                fs::rename(original.join("target"), &dest).unwrap();
            } else {
                fs::rename(dest.join("lock"), dest.join("old-lock")).unwrap();
                let _ = exclusive(&dest.join("lock")).unwrap();
            }
            assert!(target.recheck(&mut g).is_err());
            assert!(target.release_checked(&mut g).is_err());
            assert_eq!(fs::read(dest.join("CURRENT.B")).unwrap(), b"selected");
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    #[ignore = "private child invoked only by exact real controller"]
    fn readonly_layout_process_interruption_child() {
        let source_path = std::env::var_os("SAMUELDB_LAYOUT_CHILD_SOURCE").unwrap();
        let target_path = std::env::var_os("SAMUELDB_LAYOUT_CHILD_TARGET").unwrap();
        let cut = std::env::var("SAMUELDB_LAYOUT_CHILD_CUT")
            .unwrap()
            .parse::<u8>()
            .unwrap();
        let ledger = ResourceLedger::new(bounds());
        let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
        let mut root =
            FixtureRoot::provision(Path::new(&source_path), scope(), &mut owner).unwrap();
        let mut fence = root.acquire(&mut owner).unwrap();
        fence
            .create_immutable(
                Name::immutable(Parent::Data, "original").unwrap(),
                b"unchanged",
                &mut owner,
            )
            .unwrap();
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let roster = [
            RestoreLayoutMember {
                name: RestoreLayoutName::StoreMeta,
                bytes: b"metadata",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Current(Slot::B),
                bytes: b"selected",
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Member(Name::immutable(Parent::Data, "page").unwrap()),
                bytes: b"payload",
            },
        ];
        let _ = fence.materialize_readonly_layout_inner(
            Path::new(&target_path),
            &roster,
            lineage,
            &mut g,
            Some(cut),
        );
        panic!("actual interrupted layout boundary not reached");
    }

    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    #[ignore = "separate serial real controller avoids inherited lock descriptors during concurrent fork/exec"]
    fn readonly_layout_real_process_interruption_preserves_no_adoption() {
        for cut in 1..=5 {
            let src = TestPath::new();
            let dest = TestPath::new();
            let successor = TestPath::new();
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "filesystem::tests::readonly_layout_process_interruption_child",
                ])
                .env("SAMUELDB_LAYOUT_CHILD_SOURCE", &src.0)
                .env("SAMUELDB_LAYOUT_CHILD_TARGET", &dest.0)
                .env("SAMUELDB_LAYOUT_CHILD_CUT", cut.to_string())
                .status()
                .unwrap();
            assert_eq!(status.code(), Some(76));
            assert!(dest.0.join("lock").exists());
            assert!(dest.0.join("data").is_dir());
            assert!(!dest.0.join("CURRENT.A").exists());
            if cut == 1 {
                assert!(!dest.0.join("Store.meta").exists());
            } else {
                let bytes = fs::read(dest.0.join("Store.meta")).unwrap();
                assert_eq!(
                    bytes,
                    if cut == 2 {
                        b"meta".as_slice()
                    } else {
                        b"metadata".as_slice()
                    }
                );
            }
            if cut < 4 {
                assert!(!dest.0.join("CURRENT.B").exists());
                assert!(!dest.0.join("data/page").exists());
            } else {
                assert_eq!(fs::read(dest.0.join("CURRENT.B")).unwrap(), b"selected");
                assert_eq!(fs::read(dest.0.join("data/page")).unwrap(), b"payload");
            }
            assert_eq!(fs::read(src.0.join("data/original")).unwrap(), b"unchanged");
            let ledger = ResourceLedger::new(bounds());
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let mut root = FixtureRoot::provision(&successor.0, scope(), &mut owner).unwrap();
            let fence = root.acquire(&mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let roster = [
                RestoreLayoutMember {
                    name: RestoreLayoutName::StoreMeta,
                    bytes: b"metadata",
                },
                RestoreLayoutMember {
                    name: RestoreLayoutName::Current(Slot::B),
                    bytes: b"selected",
                },
            ];
            assert!(fence
                .materialize_readonly_layout(&dest.0, &roster, lineage, &mut g)
                .is_err());
            assert!(FixtureRoot::provision(&dest.0, scope(), &mut g).is_err());
            drop(fence);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }
    #[test]
    fn detached_archive_actual_source_and_fresh_layout_twice_readback_without_live_database() {
        let src = TestPath::new();
        let dest = TestPath::new();
        let raw = b"metadata|selected|payload";
        let positive_bound = bounds()
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 2_000_000);
        let ledger = ResourceLedger::new(positive_bound);
        let mut owner = ledger.admit(Estimate::known(positive_bound)).unwrap();
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let fixture = DetachedArchiveFixture::provision(&src.0, raw, lineage, &mut g).unwrap();
        assert!(!src.0.join("Store.meta").exists());
        assert!(!src.0.join("CURRENT.A").exists());
        assert_eq!(
            fs::metadata(src.0.join(DETACHED_ARCHIVE_NAME))
                .unwrap()
                .mode()
                & 0o777,
            0o400
        );
        let bytes = fixture.bytes(&mut g).unwrap();
        assert_eq!(bytes, raw);
        assert!(!std::ptr::eq(bytes, raw.as_slice()));
        let roster = [
            RestoreLayoutMember {
                name: RestoreLayoutName::StoreMeta,
                bytes: &bytes[..8],
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Current(Slot::B),
                bytes: &bytes[9..17],
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Member(Name::immutable(Parent::Data, "page").unwrap()),
                bytes: &bytes[18..],
            },
        ];
        let copied = [
            RestoreLayoutMember {
                name: RestoreLayoutName::StoreMeta,
                bytes: &raw[..8],
            },
            RestoreLayoutMember {
                name: RestoreLayoutName::Current(Slot::B),
                bytes: &bytes[9..17],
            },
        ];
        assert!(fixture
            .materialize_readonly_layout(&dest.0, &copied, lineage, &mut g)
            .is_err());
        assert!(!dest.0.exists());
        assert!(fixture
            .materialize_readonly_layout(&src.0, &roster, lineage, &mut g)
            .is_err());
        assert!(fixture
            .materialize_readonly_layout(&src.0.join("nested"), &roster, lineage, &mut g)
            .is_err());
        let target = fixture
            .materialize_readonly_layout(&dest.0, &roster, lineage, &mut g)
            .unwrap();
        let source_contender = OpenOptions::new()
            .read(true)
            .write(true)
            .open(src.0.join("lock"))
            .unwrap();
        let target_contender = OpenOptions::new()
            .read(true)
            .write(true)
            .open(dest.0.join("lock"))
            .unwrap();
        for (index, entry) in roster.iter().enumerate() {
            let index = units(index).unwrap();
            let one = target.read_member(index, &mut g).unwrap();
            let two = target.read_member(index, &mut g).unwrap();
            assert_eq!(one.as_slice(), entry.bytes);
            assert_eq!(two.as_slice(), entry.bytes);
            assert!(!std::ptr::eq(one.as_slice(), two.as_slice()));
            assert!(matches!(
                source_contender.try_lock(),
                Err(TryLockError::WouldBlock)
            ));
            assert!(matches!(
                target_contender.try_lock(),
                Err(TryLockError::WouldBlock)
            ));
            one.into_charged().release_checked().unwrap();
            two.into_charged().release_checked().unwrap();
        }
        target.recheck(&mut g).unwrap();
        target.release_checked(&mut g).unwrap();
        target_contender.try_lock().unwrap();
        target_contender.unlock().unwrap();
        assert!(matches!(
            source_contender.try_lock(),
            Err(TryLockError::WouldBlock)
        ));
        assert!(fixture
            .materialize_readonly_layout(&dest.0, &roster, lineage, &mut g)
            .is_err());
        fixture.release_checked(&mut g).unwrap();
        source_contender.try_lock().unwrap();
        source_contender.unlock().unwrap();
        assert_eq!(fs::read(src.0.join(DETACHED_ARCHIVE_NAME)).unwrap(), raw);
        assert_eq!(fs::read(dest.0.join("Store.meta")).unwrap(), b"metadata");
        assert_eq!(fs::read(dest.0.join("CURRENT.B")).unwrap(), b"selected");
        assert!(!dest.0.join("CURRENT.A").exists());
        assert!(FixtureRoot::provision(&dest.0, scope(), &mut g).is_err());
        assert!(FixtureRoot::provision(&src.0, scope(), &mut g).is_err());
        g.release_checked().unwrap();
        owner.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn detached_archive_actual_source_change_while_target_retained_refuses_and_sticks() {
        let raw = b"metadata|selected";
        let positive_bound = bounds()
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 2_000_000);
        for mode in 0..5 {
            let src = TestPath::new();
            let dest = TestPath::new();
            let moved = TestPath::new();
            let ledger = ResourceLedger::new(positive_bound);
            let foreign_ledger = ResourceLedger::new(positive_bound);
            let mut foreign = foreign_ledger
                .admit(Estimate::known(positive_bound))
                .unwrap();
            let mut owner = ledger.admit(Estimate::known(positive_bound)).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let fixture = DetachedArchiveFixture::provision(&src.0, raw, lineage, &mut g).unwrap();
            let bytes = fixture.bytes(&mut g).unwrap();
            let roster = [
                RestoreLayoutMember {
                    name: RestoreLayoutName::StoreMeta,
                    bytes: &bytes[..8],
                },
                RestoreLayoutMember {
                    name: RestoreLayoutName::Current(Slot::B),
                    bytes: &bytes[9..],
                },
            ];
            let target = fixture
                .materialize_readonly_layout(&dest.0, &roster, lineage, &mut g)
                .unwrap();
            let archive = src.0.join(DETACHED_ARCHIVE_NAME);
            match mode {
                0 => {
                    fs::set_permissions(&archive, fs::Permissions::from_mode(0o600)).unwrap();
                    fs::write(&archive, b"metadata|changed!").unwrap();
                    fs::set_permissions(&archive, fs::Permissions::from_mode(0o400)).unwrap();
                    assert!(target.recheck(&mut g).is_err());
                    fs::set_permissions(&archive, fs::Permissions::from_mode(0o600)).unwrap();
                    fs::write(&archive, raw).unwrap();
                    fs::set_permissions(&archive, fs::Permissions::from_mode(0o400)).unwrap();
                }
                1 => {
                    fs::rename(&archive, src.0.join("old-archive")).unwrap();
                    fs::write(&archive, raw).unwrap();
                    fs::set_permissions(&archive, fs::Permissions::from_mode(0o400)).unwrap();
                }
                2 => {
                    fs::rename(&src.0, &moved.0).unwrap();
                    fs::create_dir(&src.0).unwrap();
                }
                3 => {
                    fs::hard_link(&archive, src.0.join("alias")).unwrap();
                }
                _ => {}
            }
            if mode == 4 {
                assert!(target.read_member(0, &mut foreign).is_err());
                let target = match target.try_release_checked(&mut foreign) {
                    Err(target) => target,
                    Ok(_) => panic!("foreign consumed target"),
                };
                target.release_checked(&mut g).unwrap();
                let fixture = match fixture.try_release_checked(&mut foreign) {
                    Err(fixture) => fixture,
                    Ok(_) => panic!("foreign consumed archive"),
                };
                fixture.release_checked(&mut g).unwrap();
            } else {
                assert!(target.recheck(&mut g).is_err());
                assert!(target.read_member(0, &mut g).is_err());
                assert!(target.release_checked(&mut g).is_err());
                assert!(fixture.recheck(&mut g).is_err());
                assert!(fixture.release_checked(&mut g).is_err());
            }
            foreign.release_checked().unwrap();
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[test]
    fn detached_archive_failed_creation_and_existing_source_never_adopted() {
        let raw = [b'z'; 512];
        let mut saw_partial = false;
        for work in (200..6000).step_by(200) {
            let src = TestPath::new();
            let ledger = ResourceLedger::new(bounds());
            let mut owner = ledger.admit(Estimate::known(bounds())).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let mut limited = g
                .split(
                    Quantities::ZERO
                        .with(Dimension::MemoryBytes, 4000)
                        .with(Dimension::RetainedBytes, 4000)
                        .with(Dimension::InputBytes, 512)
                        .with(Dimension::WorkUnits, work),
                )
                .unwrap();
            match DetachedArchiveFixture::provision(&src.0, &raw, lineage, &mut limited) {
                Ok(fixture) => fixture.release_checked(&mut g).unwrap(),
                Err(_) => {
                    if src.0.exists() {
                        saw_partial = true;
                        let before = fs::read(src.0.join(DETACHED_ARCHIVE_NAME)).ok();
                        if let Some(data) = &before {
                            assert!(raw.starts_with(data));
                        }
                        assert!(
                            DetachedArchiveFixture::provision(&src.0, &raw, lineage, &mut g)
                                .is_err()
                        );
                        assert_eq!(fs::read(src.0.join(DETACHED_ARCHIVE_NAME)).ok(), before);
                    }
                }
            }
            limited.release_checked().unwrap();
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
        assert!(saw_partial);
    }

    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    #[ignore = "private child invoked only by exact real controller"]
    fn detached_archive_process_interruption_child() {
        let path = std::env::var_os("SAMUELDB_ARCHIVE_CHILD_SOURCE").unwrap();
        let cut = std::env::var("SAMUELDB_ARCHIVE_CHILD_CUT")
            .unwrap()
            .parse::<u8>()
            .unwrap();
        let positive_bound = bounds()
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 2_000_000);
        let ledger = ResourceLedger::new(positive_bound);
        let mut owner = ledger.admit(Estimate::known(positive_bound)).unwrap();
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let _ = DetachedArchiveFixture::provision_inner(
            Path::new(&path),
            b"detached-archive-bytes",
            lineage,
            &mut g,
            Some(cut),
        );
        panic!("actual detached archive interrupted boundary not reached");
    }
    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    #[ignore = "separate serial real controller avoids inherited lock descriptors during concurrent fork/exec"]
    fn detached_archive_real_process_interruption_never_adopts() {
        let expected = b"detached-archive-bytes";
        let positive_bound = bounds()
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 2_000_000);
        for cut in 1..=4 {
            let src = TestPath::new();
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "filesystem::tests::detached_archive_process_interruption_child",
                ])
                .env("SAMUELDB_ARCHIVE_CHILD_SOURCE", &src.0)
                .env("SAMUELDB_ARCHIVE_CHILD_CUT", cut.to_string())
                .status()
                .unwrap();
            assert_eq!(status.code(), Some(77));
            assert!(src.0.join("lock").exists());
            let file = src.0.join(DETACHED_ARCHIVE_NAME);
            if cut == 1 {
                assert!(!file.exists());
            } else if cut == 2 {
                assert_eq!(fs::read(&file).unwrap(), &expected[..expected.len() / 2]);
            } else {
                assert_eq!(fs::read(&file).unwrap(), expected);
                assert_eq!(fs::metadata(&file).unwrap().mode() & 0o777, 0o400);
            }
            assert!(!src.0.join("Store.meta").exists());
            assert!(!src.0.join("CURRENT.A").exists());
            let before = fs::read(&file).ok();
            let ledger = ResourceLedger::new(positive_bound);
            let mut owner = ledger.admit(Estimate::known(positive_bound)).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            assert!(DetachedArchiveFixture::provision(&src.0, expected, lineage, &mut g).is_err());
            assert!(FixtureRoot::provision(&src.0, scope(), &mut g).is_err());
            assert_eq!(fs::read(&file).ok(), before);
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[cfg(feature = "relocation-authority-fixture")]
    fn authority_test_bound() -> Quantities {
        bounds()
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 2_000_000)
    }
    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    fn actual_authority_journal_full_predecessor_cas_and_exact_resolution() {
        let src = TestPath::new();
        let dst = TestPath::new();
        let authority = TestPath::new();
        let bound = authority_test_bound();
        let ledger = ResourceLedger::new(bound);
        let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
        let mut source = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
        let mut target = FixtureRoot::provision(&dst.0, scope(), &mut owner).unwrap();
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let journal = LocalAuthorityJournal::provision(
            &authority.0,
            source.authority_endpoint(&mut g).unwrap(),
            target.authority_endpoint(&mut g).unwrap(),
            1,
            b"source assigned",
            lineage,
            &mut g,
        )
        .unwrap();
        let source_fence = source.acquire(&mut g).unwrap();
        let target_fence = target.acquire(&mut g).unwrap();
        assert_ne!(journal.source_identity(), journal.target_identity());
        assert_eq!(
            journal.source_identity(),
            source_fence.relocation_root_identity()
        );
        assert_eq!(
            journal.target_identity(),
            target_fence.relocation_root_identity()
        );
        let mut guard = journal.acquire(1, b"source assigned", &mut g).unwrap();
        assert_eq!(guard.bytes(), b"source assigned");
        assert!(guard.matches_source(source_fence.root_witness()));
        assert!(!guard.matches_target(source_fence.root_witness()));
        assert!(guard.matches_target(target_fence.root_witness()));
        guard.recheck_effect_root(&source_fence, &mut g).unwrap();
        assert!(journal.acquire(1, b"source assigned", &mut g).is_err());
        assert!(guard
            .compare_append(1, b"wrong same gen", 2, b"frozen", &mut g)
            .is_err());
        assert!(guard
            .compare_append(1, b"source assigned", 3, b"skip", &mut g)
            .is_err());
        guard
            .compare_append(1, b"source assigned", 2, b"frozen", &mut g)
            .unwrap();
        assert_eq!(guard.generation(), 2);
        assert_eq!(guard.bytes(), b"frozen");
        guard
            .compare_append(2, b"frozen", 3, b"no writer", &mut g)
            .unwrap();
        guard.release_checked(&mut g).unwrap();
        assert!(journal.acquire(2, b"frozen", &mut g).is_err());
        assert!(journal.resolve(3, b"wrong writer", &mut g).is_err());
        let guard = journal.resolve(3, b"no writer", &mut g).unwrap();
        guard.recheck(&mut g).unwrap();
        guard.release_checked(&mut g).unwrap();
        assert_eq!(
            fs::metadata(authority.0.join("authority-00000000000000000003"))
                .unwrap()
                .mode()
                & 0o777,
            0o400
        );
        assert!(!authority.0.join(AUTHORITY_PENDING).exists());
        drop(source_fence);
        drop(target_fence);
        journal.release_checked(&mut g).unwrap();
        assert!(FixtureRoot::provision(&authority.0, scope(), &mut g).is_err());
        g.release_checked().unwrap();
        owner.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    fn actual_authority_quiescence_excludes_both_endpoints_and_fences_changed_directory() {
        for mode in 0..3 {
            let src = TestPath::new();
            let dst = TestPath::new();
            let authority = TestPath::new();
            let moved = TestPath::new();
            let bound = authority_test_bound();
            let ledger = ResourceLedger::new(bound);
            let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
            let mut source = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let mut target = FixtureRoot::provision(&dst.0, scope(), &mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let journal = LocalAuthorityJournal::provision(
                &authority.0,
                source.authority_endpoint(&mut g).unwrap(),
                target.authority_endpoint(&mut g).unwrap(),
                1,
                b"source assigned",
                lineage,
                &mut g,
            )
            .unwrap();
            let mut guard = journal.acquire(1, b"source assigned", &mut g).unwrap();
            let source_live = source.acquire(&mut g).unwrap();
            assert!(guard.acquire_quiescence(&mut g).is_err());
            drop(source_live);
            let target_live = target.acquire(&mut g).unwrap();
            assert!(guard.acquire_quiescence(&mut g).is_err());
            // Acquiring source after failed target acquisition verifies rollback
            // of the partial local lock custody, not physical write rollback.
            drop(source.acquire(&mut g).unwrap());
            drop(target_live);
            let mut quiet = guard.acquire_quiescence(&mut g).unwrap();
            assert!(source.acquire(&mut g).is_err());
            assert!(target.acquire(&mut g).is_err());
            quiet
                .compare_append(1, b"source assigned", 2, b"no writer", &mut g)
                .unwrap();
            match mode {
                0 => {
                    quiet
                        .compare_append(2, b"no writer", 3, b"target prepared", &mut g)
                        .unwrap();
                    quiet.release_checked(&mut g).unwrap();
                    assert_eq!(guard.generation(), 3);
                    assert_eq!(guard.bytes(), b"target prepared");
                    guard.release_checked(&mut g).unwrap();
                    drop(source.acquire(&mut g).unwrap());
                    drop(target.acquire(&mut g).unwrap());
                }
                1 => {
                    fs::rename(dst.0.join("data"), &moved.0).unwrap();
                    fs::create_dir(dst.0.join("data")).unwrap();
                    assert!(quiet
                        .compare_append(2, b"no writer", 3, b"target prepared", &mut g)
                        .is_err());
                    assert!(!authority.0.join("authority-00000000000000000003").exists());
                    fs::remove_dir(dst.0.join("data")).unwrap();
                    fs::rename(&moved.0, dst.0.join("data")).unwrap();
                    assert!(quiet.release_checked(&mut g).is_err());
                    assert!(guard.release_checked(&mut g).is_err());
                }
                _ => {
                    drop(quiet);
                    assert!(guard.recheck(&mut g).is_err());
                    assert!(guard.release_checked(&mut g).is_err());
                }
            }
            journal.release_checked(&mut g).unwrap();
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[cfg(feature = "private-staging-row-recovery-fixture")]
    fn actual_retired_witness_case(mode: u8) {
        actual_retired_witness_case_at(mode, TestPath::new());
    }

    #[cfg(feature = "private-staging-row-recovery-fixture")]
    fn actual_retired_witness_case_at(mode: u8, parent: TestPath) {
        let bound = bounds()
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 2_000_000);
        let ledger = ResourceLedger::new(bound);
        let mut g = ledger.admit(Estimate::known(bound)).unwrap();
        let read_parent = DisposableReadParent::create(&parent.0, scope(), &mut g).unwrap();
        let path = parent.0.join("store");
        let mut root = FixtureRoot::provision(&path, scope(), &mut g).unwrap();
        let mut fence = root.acquire(&mut g).unwrap();
        let name = Name::immutable(Parent::Wal, "wal0").unwrap();
        let wal = fence.create_active_wal(name, b"prior wal", &mut g).unwrap();
        let prior = wal.witness();
        fence
            .create_immutable(Name::store_meta(), b"meta", &mut g)
            .unwrap();
        let captured = read_parent.capture_live(&mut g).unwrap();
        let target = captured.capture_target(name, &mut g).unwrap();
        let meta = captured.capture_target(Name::store_meta(), &mut g).unwrap();
        let absent = captured.capture_slot(Slot::B, &mut g).unwrap();
        drop(wal);
        let original = fence.root_witness();
        fence.release_read_checked(original, &mut g).unwrap();
        let read = captured.acquire_exclusive_observation(&mut g).unwrap();
        let actual = read.read_captured(&target, &mut g).unwrap().unwrap();
        let observed_meta = read.read_captured(&meta, &mut g).unwrap().unwrap();
        let targets = [&meta, &target, &absent];
        let members = [&observed_meta, &actual];
        let evidence = || FixtureAppendEvidence {
            targets: &targets,
            members: &members,
            original: &target,
            prior,
            actual: &actual,
            exact: b"prior wal",
        };
        let custody = match read.into_private_append_custody(evidence(), &mut g) {
            Ok(c) => c,
            Err(_) => panic!("custody"),
        };
        let writer = match custody.adopt_private_writable(evidence(), &mut g) {
            Ok(c) => c,
            Err(_) => panic!("adoption"),
        };
        let selection = private_selection();
        let mut stage = match writer.prepare_append(evidence(), selection, b" suffix", &mut g) {
            Ok(c) => c,
            Err(_) => panic!("plan"),
        };
        stage.append_once(selection, evidence(), &mut g).unwrap();
        stage.barrier(selection, evidence(), &mut g).unwrap();
        let post = stage.readback(selection, evidence(), &mut g).unwrap();
        stage
            .recheck_confirmed_image(selection, evidence(), &post, &mut g)
            .unwrap();
        if mode == 1 {
            let mut sibling =
                ByteBuffer::allocate(&mut g, units(post.len()).unwrap(), false).unwrap();
            sibling.try_extend_from_slice(post.as_slice()).unwrap();
            assert!(stage
                .recheck_confirmed_image(selection, evidence(), &sibling, &mut g)
                .is_err());
            assert!(stage
                .recheck_confirmed_image(selection, evidence(), &post, &mut g)
                .is_err());
            sibling.into_charged().release_checked().unwrap();
            post.into_charged().release_checked().unwrap();
            actual.release_checked().unwrap();
            observed_meta.release_checked().unwrap();
            target.release_checked().unwrap();
            meta.release_checked().unwrap();
            absent.release_checked().unwrap();
            assert!(stage.release_checked(&mut g).is_err());
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            return;
        }
        let witness = match stage.retain_post_append_witness(selection, evidence(), post, &mut g) {
            Ok(w) => w,
            Err(_) => panic!("exact returned postimage retirement witness"),
        };
        assert_eq!(witness.bytes(), b"prior wal suffix");
        assert_eq!(witness.extent(), 16);
        assert_eq!(witness.selection(), selection);
        assert!(witness.prior_wal() == prior);
        assert!(captured.acquire_exclusive_observation(&mut g).is_err());
        assert!(!witness.retired.load(Ordering::Acquire));
        actual.release_checked().unwrap();
        observed_meta.release_checked().unwrap();
        target.release_checked().unwrap();
        meta.release_checked().unwrap();
        absent.release_checked().unwrap();
        if mode == 3 {
            assert!(stage.release_unresolved_checked(&mut g).is_err());
        } else if mode == 6 {
            assert!(stage.release_checked(&mut g).is_err());
        } else {
            stage.release_retired_checked(&witness, &mut g).unwrap();
        }
        if mode == 4 || mode == 5 {
            let action = if mode == 4 { "exit" } else { "replace" };
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "filesystem::tests::selected_read_only_exclusive_child",
                ])
                .env("SDB_EXCLUSIVE_TEST_ROOT", &path)
                .env("SDB_EXCLUSIVE_TEST_MODE", action)
                .status()
                .unwrap()
                .code();
            assert_eq!(status, Some(78));
        }
        let fresh = captured.acquire_exclusive_observation(&mut g).unwrap();
        assert!(root.acquire(&mut g).is_err());
        #[cfg(feature = "private-staging-plan-disposition-fixture")]
        if mode == 0 || mode == 4 || mode == 7 || mode == 8 || mode >= 9 {
            let observed = match witness.into_fresh_exclusive(fresh, &mut g) {
                Ok(value) => value,
                Err(_) => panic!("fresh actual successor observation"),
            };
            assert_eq!(observed.bytes(), b"prior wal suffix");
            assert!(!observed
                .actual
                .bytes
                .matches_original_custody(observed.witness.postimage.original_custody()));
            assert_eq!(observed.extent(), 16);
            assert_eq!(observed.selection(), selection);
            assert!(observed.prior_wal() == prior);
            assert!(captured.acquire_read(&mut g).is_err());
            assert!(captured.acquire_exclusive_observation(&mut g).is_err());
            if mode == 4 {
                let code = std::process::Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--ignored",
                        "--exact",
                        "filesystem::tests::selected_read_only_exclusive_child",
                    ])
                    .env("SDB_EXCLUSIVE_TEST_ROOT", &path)
                    .env("SDB_EXCLUSIVE_TEST_MODE", "busy")
                    .status()
                    .unwrap()
                    .code();
                assert_eq!(code, Some(79));
            }
            #[cfg(feature = "private-staging-next-owner-fixture")]
            if mode == 4 || mode >= 9 {
                let next = FixturePrivateAppendSelection {
                    runtime_incarnation: selection.runtime_incarnation.checked_add(1).unwrap(),
                    runtime_fence: selection.runtime_fence.checked_add(1).unwrap(),
                    qualification_generation: selection
                        .qualification_generation
                        .checked_add(1)
                        .unwrap(),
                    expected_offset: observed.extent(),
                    ..selection
                };
                let mut wrong = next;
                wrong.expected_offset -= 1;
                let observed = match observed.into_next_custody(wrong, &mut g) {
                    Err((owner, _)) => owner,
                    Ok(_) => panic!("overlapping old extent bound next custody"),
                };
                wrong = next;
                wrong.runtime_incarnation = selection.runtime_incarnation;
                let observed = match observed.into_next_custody(wrong, &mut g) {
                    Err((owner, _)) => owner,
                    Ok(_) => panic!("reused old incarnation bound next custody"),
                };
                wrong = next;
                wrong.store = [9; 16];
                let observed = match observed.into_next_custody(wrong, &mut g) {
                    Err((owner, _)) => owner,
                    Ok(_) => panic!("foreign StoreID bound next custody"),
                };
                let custody = match observed.into_next_custody(next, &mut g) {
                    Ok(value) => value,
                    Err(_) => panic!("exact next physical custody"),
                };
                assert_eq!(custody.selection(), next);
                assert_eq!(custody.prior_selection(), selection);
                assert_eq!(custody.extent(), 16);
                assert_eq!(custody.bytes(), b"prior wal suffix");
                assert!(custody.prior_wal() == prior);
                assert!(captured.acquire_read(&mut g).is_err());
                assert!(captured.acquire_exclusive_observation(&mut g).is_err());
                assert!(root.acquire(&mut g).is_err());
                assert!(custody.recheck(wrong, &mut g).is_err());
                custody.recheck(next, &mut g).unwrap();
                if mode == 4 {
                    let code = std::process::Command::new(std::env::current_exe().unwrap())
                        .args([
                            "--ignored",
                            "--exact",
                            "filesystem::tests::selected_read_only_exclusive_child",
                        ])
                        .env("SDB_EXCLUSIVE_TEST_ROOT", &path)
                        .env("SDB_EXCLUSIVE_TEST_MODE", "busy")
                        .status()
                        .unwrap()
                        .code();
                    assert_eq!(code, Some(79));
                }
                #[cfg(feature = "private-staging-next-dispatch-fixture")]
                if mode >= 13 {
                    let custody = match custody.prepare_next_append(wrong, b" next", &mut g) {
                        Err((owner, _)) => owner,
                        Ok(_) => panic!("wrong selection accepted for next append"),
                    };
                    let custody = match custody.prepare_next_append(next, b"", &mut g) {
                        Err((owner, _)) => owner,
                        Ok(_) => panic!("empty suffix accepted"),
                    };
                    let mut next_stage = match custody.prepare_next_append(next, b" next", &mut g) {
                        Ok(stage) => stage,
                        Err(_) => panic!("exact next append preparation"),
                    };
                    assert!(!next_stage.possible_submission());
                    assert_eq!(next_stage.selection(), next);
                    assert_eq!(
                        fs::read(path.join("wal/wal0")).unwrap(),
                        b"prior wal suffix"
                    );
                    assert!(captured.acquire_read(&mut g).is_err());
                    assert!(captured.acquire_exclusive_observation(&mut g).is_err());
                    assert!(root.acquire(&mut g).is_err());
                    assert!(next_stage.append_once(wrong, &mut g).is_err());
                    assert!(next_stage.barrier(next, &mut g).is_err());
                    assert!(!next_stage.possible_submission());
                    if mode == 18 {
                        let code = std::process::Command::new(std::env::current_exe().unwrap())
                            .args([
                                "--ignored",
                                "--exact",
                                "filesystem::tests::selected_read_only_exclusive_child",
                            ])
                            .env("SDB_EXCLUSIVE_TEST_ROOT", &path)
                            .env("SDB_EXCLUSIVE_TEST_MODE", "busy")
                            .status()
                            .unwrap()
                            .code();
                        assert_eq!(code, Some(79));
                        std::process::exit(78);
                    }
                    let expected: &[u8];
                    if mode == 14 || mode == 19 {
                        assert!(next_stage.append_inner(next, &mut g, Some(2)).is_err());
                        assert!(next_stage.possible_submission());
                        if mode == 19 {
                            std::process::exit(78);
                        }
                        assert!(next_stage.append_once(next, &mut g).is_err());
                        assert!(next_stage.barrier(next, &mut g).is_err());
                        assert!(next_stage.release_checked(&mut g).is_err());
                        expected = b"prior wal suffix n";
                    } else if mode == 17 {
                        fs::write(path.join("Store.meta"), b"evil").unwrap();
                        assert!(next_stage.append_once(next, &mut g).is_err());
                        assert!(!next_stage.possible_submission());
                        fs::write(path.join("Store.meta"), b"meta").unwrap();
                        assert!(next_stage.append_once(next, &mut g).is_err());
                        assert!(next_stage.release_checked(&mut g).is_err());
                        expected = b"prior wal suffix";
                    } else {
                        next_stage.append_once(next, &mut g).unwrap();
                        assert!(next_stage.possible_submission());
                        assert!(next_stage.append_once(next, &mut g).is_err());
                        if mode == 20 {
                            std::process::exit(78);
                        }
                        if mode == 15 {
                            fs::write(path.join("wal/wal0"), b"prior wal suffix evil").unwrap();
                            assert!(next_stage.barrier(next, &mut g).is_err());
                            fs::write(path.join("wal/wal0"), b"prior wal suffix next").unwrap();
                            assert!(next_stage.barrier(next, &mut g).is_err());
                            assert!(next_stage.release_unresolved_checked(&mut g).is_err());
                        } else {
                            next_stage.barrier(next, &mut g).unwrap();
                            assert!(next_stage.barrier(next, &mut g).is_err());
                            let actual = next_stage.readback(next, &mut g).unwrap();
                            assert_eq!(actual.as_slice(), b"prior wal suffix next");
                            assert!(next_stage.readback(next, &mut g).is_err());
                            next_stage
                                .recheck_confirmed_image(next, &actual, &mut g)
                                .unwrap();
                            if mode == 21 {
                                std::process::exit(78);
                            }
                            if mode == 16 {
                                let mut sibling = ByteBuffer::allocate(
                                    &mut g,
                                    units(actual.len()).unwrap(),
                                    false,
                                )
                                .unwrap();
                                sibling.try_extend_from_slice(actual.as_slice()).unwrap();
                                assert!(next_stage
                                    .recheck_confirmed_image(next, &sibling, &mut g)
                                    .is_err());
                                assert!(next_stage
                                    .recheck_confirmed_image(next, &actual, &mut g)
                                    .is_err());
                                sibling.into_charged().release_checked().unwrap();
                            }
                            actual.into_charged().release_checked().unwrap();
                            if mode == 16 {
                                assert!(next_stage.release_checked(&mut g).is_err());
                            } else {
                                next_stage.release_checked(&mut g).unwrap();
                            }
                        }
                        expected = b"prior wal suffix next";
                    }
                    assert_eq!(fs::read(path.join("wal/wal0")).unwrap(), expected);
                    assert_eq!(fs::read(path.join("Store.meta")).unwrap(), b"meta");
                    captured
                        .acquire_read(&mut g)
                        .unwrap()
                        .release_read_checked(&mut g)
                        .unwrap();
                    g.release_checked().unwrap();
                    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
                    return;
                }
                if mode == 10 {
                    fs::write(path.join("Store.meta"), b"evil").unwrap();
                    assert!(custody.recheck(next, &mut g).is_err());
                    fs::write(path.join("Store.meta"), b"meta").unwrap();
                    assert!(custody.recheck(next, &mut g).is_err());
                    assert!(custody.release_checked(&mut g).is_err());
                } else if mode == 11 {
                    let member = path.join("wal/wal0");
                    let exact = fs::read(&member).unwrap();
                    fs::remove_file(&member).unwrap();
                    fs::write(&member, exact).unwrap();
                    fs::set_permissions(&member, fs::Permissions::from_mode(0o600)).unwrap();
                    assert!(custody.recheck(next, &mut g).is_err());
                    assert!(custody.release_checked(&mut g).is_err());
                } else if mode == 12 {
                    assert_eq!(
                        custody.release_unresolved_checked(&mut g),
                        Err(unresolved())
                    );
                } else {
                    custody.release_checked(&mut g).unwrap();
                }
                assert_eq!(
                    fs::read(path.join("wal/wal0")).unwrap(),
                    b"prior wal suffix"
                );
                captured
                    .acquire_read(&mut g)
                    .unwrap()
                    .release_read_checked(&mut g)
                    .unwrap();
                g.release_checked().unwrap();
                assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
                return;
            }
            observed.recheck(&mut g).unwrap();
            if mode == 7 {
                fs::write(path.join("Store.meta"), b"evil").unwrap();
                assert!(observed.recheck(&mut g).is_err());
                fs::write(path.join("Store.meta"), b"meta").unwrap();
                assert!(observed.recheck(&mut g).is_err());
                assert!(observed.release_checked(&mut g).is_err());
            } else if mode == 8 {
                let member = path.join("wal/wal0");
                let exact = fs::read(&member).unwrap();
                fs::remove_file(&member).unwrap();
                fs::write(&member, exact).unwrap();
                fs::set_permissions(&member, fs::Permissions::from_mode(0o600)).unwrap();
                assert!(observed.recheck(&mut g).is_err());
                assert!(observed.release_checked(&mut g).is_err());
            } else {
                observed.release_checked(&mut g).unwrap();
            }
            captured
                .acquire_read(&mut g)
                .unwrap()
                .release_read_checked(&mut g)
                .unwrap();
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            return;
        }
        if mode == 0 || mode == 4 {
            witness
                .recheck_fresh_exclusive_original(&fresh, &mut g)
                .unwrap();
            assert!(captured.acquire_read(&mut g).is_err());
        } else if mode == 2 {
            witness
                .recheck_fresh_exclusive_original(&fresh, &mut g)
                .unwrap();
            fs::write(path.join("Store.meta"), b"evil").unwrap();
            assert!(witness
                .recheck_fresh_exclusive_original(&fresh, &mut g)
                .is_err());
            fs::write(path.join("Store.meta"), b"meta").unwrap();
            assert!(witness
                .recheck_fresh_exclusive_original(&fresh, &mut g)
                .is_err());
        } else {
            #[cfg(feature = "private-staging-plan-disposition-fixture")]
            {
                let (w, f, _) = match witness.into_fresh_exclusive(fresh, &mut g) {
                    Ok(_) => panic!("unretired or replaced witness unexpectedly qualified"),
                    Err(owners) => owners,
                };
                assert!(captured.acquire_read(&mut g).is_err());
                w.release_checked(&g).unwrap();
                f.release_read_checked(&mut g).unwrap();
                g.release_checked().unwrap();
                assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
                return;
            }
            #[cfg(not(feature = "private-staging-plan-disposition-fixture"))]
            assert!(witness
                .recheck_fresh_exclusive_original(&fresh, &mut g)
                .is_err());
        }
        witness.release_checked(&g).unwrap();
        fresh.release_read_checked(&mut g).unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[cfg(feature = "private-staging-row-recovery-fixture")]
    #[test]
    fn selected_actual_postappend_witness_retirement_fresh_exclusive_and_substitution() {
        for mode in 0..4 {
            actual_retired_witness_case(mode);
        }
        actual_retired_witness_case(6);
    }
    #[cfg(feature = "private-staging-plan-disposition-fixture")]
    #[test]
    fn selected_fresh_successor_observation_retains_lock_and_refuses_physical_change() {
        actual_retired_witness_case(7);
        actual_retired_witness_case(8);
    }
    #[cfg(feature = "private-staging-next-owner-fixture")]
    #[test]
    fn selected_next_private_owner_custody_exact_nonserving_transfer() {
        for mode in 9..=12 {
            actual_retired_witness_case(mode);
        }
    }
    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    #[test]
    fn selected_next_private_actual_append_once_barrier_and_readback() {
        for mode in 13..=17 {
            actual_retired_witness_case(mode);
        }
    }

    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    #[test]
    #[ignore = "private actual second-stage subprocess entry"]
    fn selected_next_private_append_process_child() {
        let root = std::env::var_os("SDB_NEXT_APPEND_ROOT").unwrap();
        let mode: u8 = std::env::var("SDB_NEXT_APPEND_MODE")
            .unwrap()
            .parse()
            .unwrap();
        assert!((18..=21).contains(&mode));
        actual_retired_witness_case_at(mode, TestPath(PathBuf::from(root)));
        panic!("expected actual abrupt child exit");
    }

    #[cfg(feature = "private-staging-next-dispatch-fixture")]
    #[test]
    #[ignore = "actual serial next private positional suffix child process interruption"]
    fn selected_next_private_append_real_process_boundaries() {
        for (mode, expected) in [
            (18, &b"prior wal suffix"[..]),
            (19, &b"prior wal suffix n"[..]),
            (20, &b"prior wal suffix next"[..]),
            (21, &b"prior wal suffix next"[..]),
        ] {
            let parent = TestPath::new();
            let code = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "filesystem::tests::selected_next_private_append_process_child",
                ])
                .env("SDB_NEXT_APPEND_ROOT", &parent.0)
                .env("SDB_NEXT_APPEND_MODE", mode.to_string())
                .status()
                .unwrap()
                .code();
            assert_eq!(code, Some(78));
            let root = parent.0.join("store");
            assert_eq!(fs::read(root.join("wal/wal0")).unwrap(), expected);
            assert_eq!(fs::read(root.join("Store.meta")).unwrap(), b"meta");
            assert_eq!(fs::read_dir(root.join("wal")).unwrap().count(), 1);
            assert_eq!(fs::read_dir(&root).unwrap().count(), 5);
            let (anchor, _) = checked_file(&root.join("lock"), false).unwrap();
            lock(&anchor).unwrap();
            anchor.unlock().unwrap();
        }
    }

    #[cfg(feature = "private-staging-row-recovery-fixture")]
    #[test]
    #[ignore = "actual independent process exit/replacement after checked physical retirement"]
    fn selected_postappend_retirement_real_process_boundaries() {
        actual_retired_witness_case(4);
        actual_retired_witness_case(5);
    }

    #[cfg(feature = "private-staging-dispatch-fixture")]
    fn private_selection() -> FixturePrivateAppendSelection {
        FixturePrivateAppendSelection {
            store: [1; 16],
            runtime_incarnation: 2,
            provider: [3; 32],
            qualification_generation: 1,
            runtime_fence: 4,
            dispatch_sequence: 1,
            request_digest: [5; 32],
            expected_offset: 9,
        }
    }

    #[cfg(feature = "private-staging-dispatch-fixture")]
    #[test]
    fn actual_selected_private_same_inode_append_barrier_and_unknown_suffix() {
        for mode in 0..3 {
            let parent = TestPath::new();
            let bound = bounds()
                .with(Dimension::MemoryBytes, 1_000_000)
                .with(Dimension::RetainedBytes, 1_000_000)
                .with(Dimension::WorkUnits, 2_000_000);
            let ledger = ResourceLedger::new(bound);
            let mut g = ledger.admit(Estimate::known(bound)).unwrap();
            let read_parent = DisposableReadParent::create(&parent.0, scope(), &mut g).unwrap();
            let path = parent.0.join("store");
            let mut root = FixtureRoot::provision(&path, scope(), &mut g).unwrap();
            let mut fence = root.acquire(&mut g).unwrap();
            let name = Name::immutable(Parent::Wal, "wal0").unwrap();
            let wal = fence.create_active_wal(name, b"prior wal", &mut g).unwrap();
            let prior = wal.witness();
            fence
                .create_immutable(Name::store_meta(), b"meta", &mut g)
                .unwrap();
            let captured = read_parent.capture_live(&mut g).unwrap();
            let target = captured.capture_target(name, &mut g).unwrap();
            let meta = captured.capture_target(Name::store_meta(), &mut g).unwrap();
            let absent = captured.capture_slot(Slot::B, &mut g).unwrap();
            drop(wal);
            let old = fence.root_witness();
            fence.release_read_checked(old, &mut g).unwrap();
            let read = captured.acquire_exclusive_observation(&mut g).unwrap();
            let actual = read.read_captured(&target, &mut g).unwrap().unwrap();
            let observed_meta = read.read_captured(&meta, &mut g).unwrap().unwrap();
            let targets = [&meta, &target, &absent];
            let members = [&observed_meta, &actual];
            let evidence = || FixtureAppendEvidence {
                targets: &targets,
                members: &members,
                original: &target,
                prior,
                actual: &actual,
                exact: b"prior wal",
            };
            let custody = match read.into_private_append_custody(evidence(), &mut g) {
                Ok(c) => c,
                Err(_) => panic!("exact original custody"),
            };
            let writer = match custody.adopt_private_writable(evidence(), &mut g) {
                Ok(c) => c,
                Err(_) => panic!("exact original writable adoption"),
            };
            writer.recheck(evidence(), &mut g).unwrap();
            let physical = path.join("wal/wal0");
            let before = fs::metadata(&physical).unwrap();
            let original_id = FileId::from(&before);
            assert_eq!(fs::read(&physical).unwrap(), b"prior wal");
            assert!(captured.acquire_read(&mut g).is_err());
            let selection = private_selection();
            let mut wrong = selection;
            wrong.expected_offset = 8;
            let writer = match writer.prepare_append(evidence(), wrong, b" suffix", &mut g) {
                Err((w, _)) => w,
                Ok(_) => panic!("overlapping plan refused"),
            };
            let mut append = match writer.prepare_append(evidence(), selection, b" suffix", &mut g)
            {
                Ok(a) => a,
                Err(_) => panic!("exact suffix plan"),
            };
            assert!(!append.possible_submission());
            assert!(append.barrier(selection, evidence(), &mut g).is_err());
            let mut wrong = selection;
            wrong.dispatch_sequence = 2;
            assert!(append.append_once(wrong, evidence(), &mut g).is_err());
            assert!(!append.possible_submission());
            if mode == 1 {
                assert!(append
                    .append_inner(selection, evidence(), &mut g, Some(2))
                    .is_err());
                assert!(append.possible_submission());
                assert_eq!(fs::read(&physical).unwrap(), b"prior wal s");
                assert!(append.append_once(selection, evidence(), &mut g).is_err());
                assert!(append.barrier(selection, evidence(), &mut g).is_err());
            } else {
                append.append_once(selection, evidence(), &mut g).unwrap();
                assert!(append.possible_submission());
                assert!(append.append_once(selection, evidence(), &mut g).is_err());
                assert_eq!(fs::read(&physical).unwrap(), b"prior wal suffix");
                assert_eq!(FileId::from(&fs::metadata(&physical).unwrap()), original_id);
                assert!(append.readback(selection, evidence(), &mut g).is_err());
                if mode == 2 {
                    fs::write(&physical, b"prior wal changed").unwrap();
                    assert!(append.barrier(selection, evidence(), &mut g).is_err());
                    fs::write(&physical, b"prior wal suffix").unwrap();
                    assert!(append.barrier(selection, evidence(), &mut g).is_err());
                } else {
                    append.barrier(selection, evidence(), &mut g).unwrap();
                    assert!(append.barrier(selection, evidence(), &mut g).is_err());
                    let post = append.readback(selection, evidence(), &mut g).unwrap();
                    assert_eq!(post.as_slice(), b"prior wal suffix");
                    append
                        .recheck_confirmed(selection, evidence(), &mut g)
                        .unwrap();
                    post.into_charged().release_checked().unwrap();
                }
            }
            assert_eq!(fs::read(path.join("Store.meta")).unwrap(), b"meta");
            actual.release_checked().unwrap();
            observed_meta.release_checked().unwrap();
            target.release_checked().unwrap();
            meta.release_checked().unwrap();
            absent.release_checked().unwrap();
            if mode == 0 {
                append.release_checked(&mut g).unwrap();
            } else {
                assert!(append.release_checked(&mut g).is_err());
            }
            let read = captured.acquire_read(&mut g).unwrap();
            read.release_read_checked(&mut g).unwrap();
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[cfg(feature = "private-staging-dispatch-fixture")]
    #[test]
    #[ignore = "private exact actual positional suffix subprocess"]
    fn selected_private_append_process_child() {
        let path = std::env::var_os("SDB_PRIVATE_APPEND_ROOT").unwrap();
        let mode = std::env::var("SDB_PRIVATE_APPEND_MODE").unwrap();
        let parent = Path::new(&path);
        let bound = bounds()
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 2_000_000);
        let ledger = ResourceLedger::new(bound);
        let mut g = ledger.admit(Estimate::known(bound)).unwrap();
        let read_parent = DisposableReadParent::create(parent, scope(), &mut g).unwrap();
        let root_path = parent.join("store");
        let mut root = FixtureRoot::provision(&root_path, scope(), &mut g).unwrap();
        let mut fence = root.acquire(&mut g).unwrap();
        let name = Name::immutable(Parent::Wal, "wal0").unwrap();
        let active = fence.create_active_wal(name, b"prior wal", &mut g).unwrap();
        let prior = active.witness();
        let captured = read_parent.capture_live(&mut g).unwrap();
        let target = captured.capture_target(name, &mut g).unwrap();
        drop(active);
        let old = fence.root_witness();
        fence.release_read_checked(old, &mut g).unwrap();
        let read = captured.acquire_exclusive_observation(&mut g).unwrap();
        let actual = read.read_captured(&target, &mut g).unwrap().unwrap();
        let targets = [&target];
        let members = [&actual];
        let evidence = || FixtureAppendEvidence {
            targets: &targets,
            members: &members,
            original: &target,
            prior,
            actual: &actual,
            exact: b"prior wal",
        };
        let custody = match read.into_private_append_custody(evidence(), &mut g) {
            Ok(c) => c,
            Err(_) => panic!("custody"),
        };
        let writer = match custody.adopt_private_writable(evidence(), &mut g) {
            Ok(c) => c,
            Err(_) => panic!("adoption"),
        };
        let selection = private_selection();
        let mut append = match writer.prepare_append(evidence(), selection, b" suffix", &mut g) {
            Ok(c) => c,
            Err(_) => panic!("plan"),
        };
        if mode == "none" {
            std::process::exit(78);
        }
        if mode == "partial" {
            assert!(append
                .append_inner(selection, evidence(), &mut g, Some(2))
                .is_err());
            std::process::exit(78);
        }
        append.append_once(selection, evidence(), &mut g).unwrap();
        if mode == "unbarriered" {
            std::process::exit(78);
        }
        append.barrier(selection, evidence(), &mut g).unwrap();
        let _actual = append.readback(selection, evidence(), &mut g).unwrap();
        std::process::exit(78);
    }

    #[cfg(feature = "private-staging-dispatch-fixture")]
    #[test]
    #[ignore = "actual serial private positional suffix process interruption controller"]
    fn selected_private_append_real_process_boundaries() {
        for (mode, expected) in [
            ("none", &b"prior wal"[..]),
            ("partial", &b"prior wal s"[..]),
            ("unbarriered", &b"prior wal suffix"[..]),
            ("barriered", &b"prior wal suffix"[..]),
        ] {
            let parent = TestPath::new();
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "filesystem::tests::selected_private_append_process_child",
                ])
                .env("SDB_PRIVATE_APPEND_ROOT", &parent.0)
                .env("SDB_PRIVATE_APPEND_MODE", mode)
                .status()
                .unwrap()
                .code();
            assert_eq!(result, Some(78));
            let root = parent.0.join("store");
            assert_eq!(fs::read(root.join("wal/wal0")).unwrap(), expected);
            assert_eq!(fs::read_dir(root.join("wal")).unwrap().count(), 1);
            assert_eq!(fs::read_dir(&root).unwrap().count(), 4);
            let (lock_file, _) = checked_file(&root.join("lock"), false).unwrap();
            lock(&lock_file).unwrap();
            lock_file.unlock().unwrap();
        }
    }

    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    fn selected_private_append_custody_binds_exact_moved_read_owners_without_writer() {
        for mode in 0..3 {
            let parent = TestPath::new();
            let bound = bounds()
                .with(Dimension::MemoryBytes, 1_000_000)
                .with(Dimension::RetainedBytes, 1_000_000)
                .with(Dimension::WorkUnits, 2_000_000);
            let ledger = ResourceLedger::new(bound);
            let foreign_ledger = ResourceLedger::new(bound);
            let mut foreign = foreign_ledger.admit(Estimate::known(bound)).unwrap();
            let mut g = ledger.admit(Estimate::known(bound)).unwrap();
            let read_parent = DisposableReadParent::create(&parent.0, scope(), &mut g).unwrap();
            let path = parent.0.join("store");
            let mut root = FixtureRoot::provision(&path, scope(), &mut g).unwrap();
            let mut fence = root.acquire(&mut g).unwrap();
            let name = Name::immutable(Parent::Wal, "wal0").unwrap();
            let wal = fence.create_active_wal(name, b"exact wal", &mut g).unwrap();
            let prior = wal.witness();
            fence
                .create_immutable(Name::store_meta(), b"meta", &mut g)
                .unwrap();
            let captured = read_parent.capture_live(&mut g).unwrap();
            let target = captured.capture_target(name, &mut g).unwrap();
            let absent = captured.capture_slot(Slot::B, &mut g).unwrap();
            let meta = captured.capture_target(Name::store_meta(), &mut g).unwrap();
            drop(wal);
            let root_witness = fence.root_witness();
            fence.release_read_checked(root_witness, &mut g).unwrap();
            let shared = captured.acquire_read(&mut g).unwrap();
            let actual = shared.read_captured(&target, &mut g).unwrap().unwrap();
            let metadata = shared.read_captured(&meta, &mut g).unwrap().unwrap();
            let evidence = FixtureAppendEvidence {
                targets: &[&meta, &absent, &target],
                members: &[&metadata, &actual],
                original: &target,
                prior,
                actual: &actual,
                exact: b"exact wal",
            };
            let shared = match shared.into_private_append_custody(evidence, &mut g) {
                Err((returned, _)) => returned,
                Ok(_) => panic!("shared cannot qualify"),
            };
            assert!(captured.acquire_exclusive_observation(&mut g).is_err());
            actual.release_checked().unwrap();
            metadata.release_checked().unwrap();
            shared.release_read_checked(&mut g).unwrap();
            let exclusive = captured.acquire_exclusive_observation(&mut g).unwrap();
            let actual = exclusive.read_captured(&target, &mut g).unwrap().unwrap();
            let metadata = exclusive.read_captured(&meta, &mut g).unwrap().unwrap();
            let replacement = exclusive.read_captured(&target, &mut g).unwrap().unwrap();
            let evidence = FixtureAppendEvidence {
                targets: &[&meta, &absent, &target],
                members: &[&metadata, &actual],
                original: &target,
                prior,
                actual: &actual,
                exact: b"wrong wal",
            };
            let exclusive = match exclusive.into_private_append_custody(evidence, &mut g) {
                Err((returned, _)) => returned,
                Ok(_) => panic!("wrong prefix cannot qualify"),
            };
            assert!(captured.acquire_read(&mut g).is_err());
            let evidence = FixtureAppendEvidence {
                targets: &[&meta, &absent, &target],
                members: &[&metadata, &actual],
                original: &target,
                prior,
                actual: &actual,
                exact: b"exact wal",
            };
            let custody = match exclusive.into_private_append_custody(evidence, &mut g) {
                Ok(c) => c,
                Err(_) => panic!("exact original owner should qualify"),
            };
            // Move all original target/read owners. Resource custody identity,
            // unlike stack address, remains the exact original backing.
            let targets = [meta, absent, target];
            let members = [metadata, actual];
            let roster_refs = [&targets[0], &targets[1], &targets[2]];
            let member_refs = [&members[0], &members[1]];
            let evidence = || FixtureAppendEvidence {
                targets: &roster_refs,
                members: &member_refs,
                original: &targets[2],
                prior,
                actual: &members[1],
                exact: b"exact wal",
            };
            assert!(custody.recheck(evidence(), &mut foreign).is_err());
            custody.recheck(evidence(), &mut g).unwrap();
            assert!(captured.acquire_read(&mut g).is_err());
            assert!(root.acquire(&mut g).is_err());
            if mode == 1 {
                let substituted = [&members[0], &replacement];
                assert!(custody
                    .recheck(
                        FixtureAppendEvidence {
                            targets: &roster_refs,
                            members: &substituted,
                            original: &targets[2],
                            prior,
                            actual: &replacement,
                            exact: b"exact wal"
                        },
                        &mut g
                    )
                    .is_err());
                assert!(custody.recheck(evidence(), &mut g).is_err());
            } else if mode == 2 {
                let original = path.join("wal/wal0");
                fs::remove_file(&original).unwrap();
                fs::write(&original, b"exact wal").unwrap();
                fs::set_permissions(&original, fs::Permissions::from_mode(0o600)).unwrap();
                assert!(custody.recheck(evidence(), &mut g).is_err());
                assert!(custody.recheck(evidence(), &mut g).is_err());
            }
            replacement.release_checked().unwrap();
            for member in members {
                member.release_checked().unwrap();
            }
            for target in targets {
                target.release_checked().unwrap();
            }
            if mode == 0 {
                custody.release_checked(&mut g).unwrap();
            } else {
                assert!(custody.release_checked(&mut g).is_err());
            }
            let read = captured.acquire_read(&mut g).unwrap();
            read.release_read_checked(&mut g).unwrap();
            g.release_checked().unwrap();
            foreign.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    fn selected_read_only_exact_roster_and_exclusive_observation() {
        let parent = TestPath::new();
        let bound = bounds()
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 2_000_000);
        let ledger = ResourceLedger::new(bound);
        let foreign_ledger = ResourceLedger::new(bound);
        let mut foreign = foreign_ledger.admit(Estimate::known(bound)).unwrap();
        let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
        let read_parent = DisposableReadParent::create(&parent.0, scope(), &mut owner).unwrap();
        let store_path = parent.0.join("store");
        let mut root = FixtureRoot::provision(&store_path, scope(), &mut owner).unwrap();
        let mut fence = root.acquire(&mut owner).unwrap();
        let manifest_name = Name::immutable(Parent::Manifests, "manifest0").unwrap();
        let wal_name = Name::immutable(Parent::Wal, "wal0").unwrap();
        fence
            .create_immutable(Name::store_meta(), b"meta", &mut owner)
            .unwrap();
        fence
            .create_immutable(Slot::A.name(), b"current", &mut owner)
            .unwrap();
        fence
            .create_immutable(manifest_name, b"manifest", &mut owner)
            .unwrap();
        let active = fence
            .create_active_wal(wal_name, b"wal bytes", &mut owner)
            .unwrap();
        let wal_witness = active.witness();
        let captured = read_parent.capture_live(&mut owner).unwrap();
        let meta = captured
            .capture_target(Name::store_meta(), &mut owner)
            .unwrap();
        let a = captured.capture_slot(Slot::A, &mut owner).unwrap();
        let b = captured.capture_slot(Slot::B, &mut owner).unwrap();
        let manifest = captured.capture_target(manifest_name, &mut owner).unwrap();
        let wal = captured.capture_target(wal_name, &mut owner).unwrap();
        let roster = [&wal, &meta, &manifest, &b, &a];
        assert!(captured.acquire_exclusive_observation(&mut owner).is_err());
        drop(active);
        let original = fence.root_witness();
        fence.release_read_checked(original, &mut owner).unwrap();
        let shared = captured.acquire_read(&mut owner).unwrap();
        assert!(!shared.is_exclusive_observation());
        shared
            .recheck_exact_captured_roster(&roster, &mut owner)
            .unwrap();
        assert!(shared
            .recheck_exact_captured_roster(&roster[..4], &mut owner)
            .is_err());
        let duplicate = [&wal, &meta, &manifest, &b, &a, &b];
        assert!(shared
            .recheck_exact_captured_roster(&duplicate, &mut owner)
            .is_err());
        assert!(shared
            .recheck_exact_captured_roster(&roster, &mut foreign)
            .is_err());
        assert!(captured.acquire_exclusive_observation(&mut owner).is_err());
        let extra = store_path.join("data/extra");
        fs::write(&extra, b"extra").unwrap();
        assert!(shared
            .recheck_exact_captured_roster(&roster, &mut owner)
            .is_err());
        fs::remove_file(extra).unwrap();
        shared
            .recheck_exact_captured_roster(&roster, &mut owner)
            .unwrap();
        let another = captured.acquire_read(&mut owner).unwrap();
        shared.release_read_checked(&mut owner).unwrap();
        assert!(captured.acquire_exclusive_observation(&mut owner).is_err());
        another.release_read_checked(&mut owner).unwrap();
        let exclusive = captured.acquire_exclusive_observation(&mut owner).unwrap();
        assert!(exclusive.is_exclusive_observation());
        assert!(captured.acquire_read(&mut owner).is_err());
        assert!(root.acquire(&mut owner).is_err());
        exclusive
            .recheck_exact_captured_roster(&roster, &mut owner)
            .unwrap();
        exclusive
            .matches_prior_wal(&wal, wal_witness, &mut owner)
            .unwrap();
        let actual = exclusive.read_captured(&wal, &mut owner).unwrap().unwrap();
        assert_eq!(actual.bytes(), b"wal bytes");
        let wal_path = store_path.join("wal/wal0");
        fs::write(&wal_path, b"bad bytes").unwrap();
        assert!(exclusive.recheck(&actual, &mut owner).is_err());
        fs::write(&wal_path, b"wal bytes").unwrap();
        let alias = store_path.join("wal/alias");
        fs::hard_link(&wal_path, &alias).unwrap();
        assert!(exclusive
            .recheck_exact_captured_roster(&roster, &mut owner)
            .is_err());
        fs::remove_file(alias).unwrap();
        exclusive
            .recheck_exact_captured_roster(&roster, &mut owner)
            .unwrap();
        actual.release_checked().unwrap();
        exclusive.release_read_checked(&mut owner).unwrap();
        let reopened = captured.acquire_exclusive_observation(&mut owner).unwrap();
        reopened
            .recheck_exact_captured_roster(&roster, &mut owner)
            .unwrap();
        reopened.release_read_checked(&mut owner).unwrap();
        for target in [meta, a, b, manifest, wal] {
            target.release_checked().unwrap();
        }
        owner.release_checked().unwrap();
        foreign.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    #[ignore = "private subprocess entry; actual original anchor lock contender or abrupt process exit"]
    fn selected_read_only_exclusive_child() {
        let path = std::env::var_os("SDB_EXCLUSIVE_TEST_ROOT").unwrap();
        let mode = std::env::var("SDB_EXCLUSIVE_TEST_MODE").unwrap();
        let path = Path::new(&path);
        let (anchor, _) = checked_file(&path.join("lock"), false).unwrap();
        if mode == "busy" {
            assert!(lock(&anchor).is_err());
            std::process::exit(79);
        }
        lock(&anchor).unwrap();
        if mode == "replace" {
            let member = path.join("wal/wal0");
            let exact = fs::read(&member).unwrap();
            fs::remove_file(&member).unwrap();
            fs::write(&member, exact).unwrap();
            fs::set_permissions(&member, fs::Permissions::from_mode(0o600)).unwrap();
        }
        std::process::exit(78);
    }

    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    #[ignore = "actual serial read-only exclusive process controller"]
    fn selected_read_only_exclusive_real_process_restart_and_refusal() {
        let parent = TestPath::new();
        let bound = bounds()
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 2_000_000);
        let ledger = ResourceLedger::new(bound);
        let mut g = ledger.admit(Estimate::known(bound)).unwrap();
        let read_parent = DisposableReadParent::create(&parent.0, scope(), &mut g).unwrap();
        let path = parent.0.join("store");
        let mut root = FixtureRoot::provision(&path, scope(), &mut g).unwrap();
        let mut fence = root.acquire(&mut g).unwrap();
        let name = Name::immutable(Parent::Wal, "wal0").unwrap();
        let active = fence.create_active_wal(name, b"original", &mut g).unwrap();
        let old = active.witness();
        let captured = read_parent.capture_live(&mut g).unwrap();
        let target = captured.capture_target(name, &mut g).unwrap();
        let absent = captured.capture_slot(Slot::B, &mut g).unwrap();
        let roster = [&target, &absent];
        let child = |mode: &str| {
            std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "filesystem::tests::selected_read_only_exclusive_child",
                ])
                .env("SDB_EXCLUSIVE_TEST_ROOT", &path)
                .env("SDB_EXCLUSIVE_TEST_MODE", mode)
                .status()
                .unwrap()
                .code()
        };
        assert_eq!(child("busy"), Some(79));
        drop(active);
        let prior = fence.root_witness();
        fence.release_read_checked(prior, &mut g).unwrap();
        let shared = captured.acquire_read(&mut g).unwrap();
        shared
            .recheck_exact_captured_roster(&roster, &mut g)
            .unwrap();
        assert_eq!(child("busy"), Some(79));
        shared.release_read_checked(&mut g).unwrap();
        assert_eq!(child("exit"), Some(78));
        let exclusive = captured.acquire_exclusive_observation(&mut g).unwrap();
        exclusive
            .recheck_exact_captured_roster(&roster, &mut g)
            .unwrap();
        exclusive.matches_prior_wal(&target, old, &mut g).unwrap();
        let actual = exclusive.read_captured(&target, &mut g).unwrap().unwrap();
        let custody = match exclusive.into_private_append_custody(
            FixtureAppendEvidence {
                targets: &roster,
                members: &[&actual],
                original: &target,
                prior: old,
                actual: &actual,
                exact: b"original",
            },
            &mut g,
        ) {
            Ok(c) => c,
            Err(_) => panic!("exact original custody must qualify"),
        };
        assert_eq!(child("busy"), Some(79));
        custody
            .recheck(
                FixtureAppendEvidence {
                    targets: &roster,
                    members: &[&actual],
                    original: &target,
                    prior: old,
                    actual: &actual,
                    exact: b"original",
                },
                &mut g,
            )
            .unwrap();
        actual.release_checked().unwrap();
        custody.release_checked(&mut g).unwrap();
        assert_eq!(child("replace"), Some(78));
        let exclusive = captured.acquire_exclusive_observation(&mut g).unwrap();
        assert!(exclusive
            .recheck_exact_captured_roster(&roster, &mut g)
            .is_err());
        assert!(exclusive.matches_prior_wal(&target, old, &mut g).is_err());
        exclusive.release_read_checked(&mut g).unwrap();
        target.release_checked().unwrap();
        absent.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "d1c-process-crash-verify")]
    #[test]
    fn selected_read_only_reopen_matches_exact_prior_wal_object() {
        let parent = TestPath::new();
        let bound = bounds()
            .with(Dimension::MemoryBytes, 1_000_000)
            .with(Dimension::RetainedBytes, 1_000_000)
            .with(Dimension::WorkUnits, 2_000_000);
        let ledger = ResourceLedger::new(bound);
        let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
        let read_parent = DisposableReadParent::create(&parent.0, scope(), &mut owner).unwrap();
        let store_path = parent.0.join("store");
        let mut root = FixtureRoot::provision(&store_path, scope(), &mut owner).unwrap();
        let mut fence = root.acquire(&mut owner).unwrap();
        let name = Name::immutable(Parent::Wal, "original-wal").unwrap();
        let other = Name::immutable(Parent::Wal, "other-wal").unwrap();
        let active = fence
            .create_active_wal(name, b"exact wal", &mut owner)
            .unwrap();
        let witness = active.witness();
        let different = fence
            .create_active_wal(other, b"exact wal", &mut owner)
            .unwrap();
        let captured = read_parent.capture_live(&mut owner).unwrap();
        let target = captured.capture_target(name, &mut owner).unwrap();
        let other_target = captured.capture_target(other, &mut owner).unwrap();
        let absent = captured.capture_slot(Slot::A, &mut owner).unwrap();
        assert!(captured.acquire_read(&mut owner).is_err());
        drop(active);
        drop(different);
        let prior = fence.root_witness();
        fence.release_read_checked(prior, &mut owner).unwrap();
        let read = captured.acquire_read(&mut owner).unwrap();
        read.matches_prior_wal(&target, witness, &mut owner)
            .unwrap();
        assert!(read
            .matches_prior_wal(&other_target, witness, &mut owner)
            .is_err());
        assert!(read
            .matches_prior_wal(&absent, witness, &mut owner)
            .is_err());
        let reopened = read.read_captured(&target, &mut owner).unwrap().unwrap();
        assert_eq!(reopened.bytes(), b"exact wal");
        reopened.release_checked().unwrap();
        let original = store_path.join("wal/original-wal");
        fs::remove_file(&original).unwrap();
        fs::write(&original, b"exact wal").unwrap();
        fs::set_permissions(&original, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(read
            .matches_prior_wal(&target, witness, &mut owner)
            .is_err());
        target.release_checked().unwrap();
        other_target.release_checked().unwrap();
        absent.release_checked().unwrap();
        drop(read);
        owner.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    fn authority_roster_index_scales_with_checked_work_and_exact_roles() {
        let keys: Vec<_> = (0..8192).map(|i| format!("m{i:05}")).collect();
        let roster: Vec<_> = keys
            .iter()
            .rev()
            .map(|key| RestoreLayoutMember {
                name: RestoreLayoutName::Member(Name::immutable(Parent::Data, key).unwrap()),
                bytes: b"payload",
            })
            .collect();
        for mode in 0..4 {
            let bound = authority_test_bound()
                .with(Dimension::WorkUnits, if mode == 3 { 20 } else { 2_000_000 });
            let ledger = ResourceLedger::new(bound);
            let mut g = ledger.admit(Estimate::known(bound)).unwrap();
            match mode {
                0 => {
                    // Old pairwise comparison alone requires 33,550,336
                    // WorkUnits for these inputs; actual admitted 2,000,000.
                    assert_eq!(
                        authority_roster_counts(&roster, &mut g).unwrap(),
                        [4, 0, 8192, 0]
                    );
                }
                1 => {
                    let duplicate = [
                        RestoreLayoutMember {
                            name: roster[0].name,
                            bytes: b"one",
                        },
                        RestoreLayoutMember {
                            name: roster[100].name,
                            bytes: b"two",
                        },
                        RestoreLayoutMember {
                            name: roster[0].name,
                            bytes: b"different payload",
                        },
                    ];
                    assert!(authority_roster_counts(&duplicate, &mut g).is_err());
                }
                2 => {
                    let roles = [
                        RestoreLayoutMember {
                            name: RestoreLayoutName::Current(Slot::B),
                            bytes: b"b",
                        },
                        RestoreLayoutMember {
                            name: RestoreLayoutName::Member(
                                Name::immutable(Parent::Wal, "same").unwrap(),
                            ),
                            bytes: b"wal",
                        },
                        RestoreLayoutMember {
                            name: RestoreLayoutName::Member(
                                Name::immutable(Parent::Data, "same").unwrap(),
                            ),
                            bytes: b"data",
                        },
                        RestoreLayoutMember {
                            name: RestoreLayoutName::Current(Slot::A),
                            bytes: b"a",
                        },
                    ];
                    assert_eq!(
                        authority_roster_counts(&roles, &mut g).unwrap(),
                        [6, 0, 1, 1]
                    );
                    assert_eq!(authority_roster_counts(&[], &mut g).unwrap(), [4, 0, 0, 0]);
                }
                _ => assert!(authority_roster_counts(&roster, &mut g).is_err()),
            }
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    fn actual_large_original_source_roster_preserves_input_order_and_refuses_extra_member() {
        let src = TestPath::new();
        let dst = TestPath::new();
        let authority = TestPath::new();
        let bound = authority_test_bound();
        let ledger = ResourceLedger::new(bound);
        let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
        let mut source = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
        let target = FixtureRoot::provision(&dst.0, scope(), &mut owner).unwrap();
        let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
        let names: Vec<_> = (0..128).map(|i| format!("m{i:05}")).collect();
        let values: Vec<_> = (0..128).map(|i| format!("bytes-{i}")).collect();
        let roster: Vec<_> = names
            .iter()
            .zip(&values)
            .rev()
            .map(|(name, bytes)| RestoreLayoutMember {
                name: RestoreLayoutName::Member(Name::immutable(Parent::Data, name).unwrap()),
                bytes: bytes.as_bytes(),
            })
            .collect();
        let mut fence = source.acquire(&mut g).unwrap();
        for entry in &roster {
            fence
                .create_immutable(entry.name.name().unwrap(), entry.bytes, &mut g)
                .unwrap();
        }
        let prior = fence.capture_original_cut(&roster, &mut g).unwrap();
        // Sorting only the temporary name index preserves exact caller order
        // and the corresponding actual original retained member identities.
        assert_eq!(prior.cut.members.as_slice().len(), roster.len());
        for (entry, member) in roster.iter().zip(prior.cut.members.as_slice()) {
            let actual = src.0.join("data").join(entry.name.name().unwrap().as_str());
            assert_eq!(member.id, FileId::from(&fs::metadata(actual).unwrap()));
        }
        let original = fence.root_witness();
        fence.release_read_checked(original, &mut g).unwrap();
        let journal = LocalAuthorityJournal::provision(
            &authority.0,
            source.authority_endpoint(&mut g).unwrap(),
            target.authority_endpoint(&mut g).unwrap(),
            1,
            b"no writer",
            lineage,
            &mut g,
        )
        .unwrap();
        let guard = journal.acquire(1, b"no writer", &mut g).unwrap();
        guard.recheck_source_cut(&prior, &mut g).unwrap();
        let extra = src.0.join("data/extra-member");
        fs::write(&extra, b"extra").unwrap();
        assert!(guard.recheck_source_cut(&prior, &mut g).is_err());
        assert!(guard.release_checked(&mut g).is_err());
        fs::remove_file(extra).unwrap();
        let guard = journal.acquire(1, b"no writer", &mut g).unwrap();
        assert!(guard.recheck_source_cut(&prior, &mut g).is_err());
        guard.release_checked(&mut g).unwrap();
        prior.release_checked(&g).unwrap();
        journal.release_checked(&mut g).unwrap();
        g.release_checked().unwrap();
        owner.release_checked().unwrap();
        assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    fn actual_original_source_cut_reopens_under_current_journal_after_drain() {
        for tamper in [false, true] {
            let src = TestPath::new();
            let dst = TestPath::new();
            let authority = TestPath::new();
            let bound = authority_test_bound();
            let ledger = ResourceLedger::new(bound);
            let foreign_ledger = ResourceLedger::new(bound);
            let mut foreign = foreign_ledger.admit(Estimate::known(bound)).unwrap();
            let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
            let mut source = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let mut target = FixtureRoot::provision(&dst.0, scope(), &mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let name = Name::immutable(Parent::Wal, "original-cut").unwrap();
            let roster = [RestoreLayoutMember {
                name: RestoreLayoutName::Member(name),
                bytes: b"closed original wal",
            }];
            let mut fence = source.acquire(&mut g).unwrap();
            fence
                .create_immutable(name, b"closed original wal", &mut g)
                .unwrap();
            let original = fence.capture_original_cut(&roster, &mut g).unwrap();
            let target_fence = target.acquire(&mut g).unwrap();
            let unrelated = target_fence.capture_original_cut(&[], &mut g).unwrap();
            let journal = LocalAuthorityJournal::provision(
                &authority.0,
                fence.authority_endpoint(&mut g).unwrap(),
                target_fence.authority_endpoint(&mut g).unwrap(),
                1,
                b"source assigned",
                lineage,
                &mut g,
            )
            .unwrap();
            let mut guard = journal.acquire(1, b"source assigned", &mut g).unwrap();
            assert!(guard.recheck_source_cut(&original, &mut g).is_err()); // old live lock
            assert!(guard.recheck_source_cut(&unrelated, &mut g).is_err()); // wrong endpoint
            assert!(guard.recheck_source_cut(&original, &mut foreign).is_err());
            let old = fence.root_witness();
            fence.release_read_checked(old, &mut g).unwrap();
            let target_old = target_fence.root_witness();
            target_fence
                .release_read_checked(target_old, &mut g)
                .unwrap();
            guard.recheck_source_cut(&original, &mut g).unwrap();
            let mut quiet = guard.acquire_quiescence(&mut g).unwrap();
            quiet.recheck_source_cut(&original, &mut g).unwrap();
            quiet
                .compare_append(1, b"source assigned", 2, b"no writer", &mut g)
                .unwrap();
            quiet.release_checked(&mut g).unwrap();
            guard.release_checked(&mut g).unwrap();
            let guard = journal.acquire(2, b"no writer", &mut g).unwrap();
            guard.recheck_source_cut(&original, &mut g).unwrap();
            if tamper {
                let path = src.0.join("wal/original-cut");
                fs::remove_file(&path).unwrap();
                fs::write(&path, b"closed original wal").unwrap();
                fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
                assert!(guard.recheck_source_cut(&original, &mut g).is_err());
                assert!(original.failed.load(Ordering::Acquire));
                assert!(guard.release_checked(&mut g).is_err());
            } else {
                guard.release_checked(&mut g).unwrap();
            }
            original.release_checked(&g).unwrap();
            unrelated.release_checked(&g).unwrap();
            journal.release_checked(&mut g).unwrap();
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            foreign.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    fn actual_authority_closed_cut_requires_exact_bytes_roster_and_original_member_identity() {
        for mode in 0..7 {
            let src = TestPath::new();
            let dst = TestPath::new();
            let authority = TestPath::new();
            let bound = authority_test_bound();
            let ledger = ResourceLedger::new(bound);
            let foreign_ledger = ResourceLedger::new(bound);
            let mut foreign = foreign_ledger.admit(Estimate::known(bound)).unwrap();
            let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
            let mut source = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let mut target = FixtureRoot::provision(&dst.0, scope(), &mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let wal = Name::immutable(Parent::Wal, "cut-wal").unwrap();
            let data = Name::immutable(Parent::Data, "prepared-data").unwrap();
            {
                let mut fence = source.acquire(&mut g).unwrap();
                for (name, bytes) in [
                    (Name::store_meta(), &b"source meta"[..]),
                    (Slot::A.name(), &b"old slot"[..]),
                    (Slot::B.name(), &b"current slot"[..]),
                    (wal, &b"wal physical bytes"[..]),
                ] {
                    fence.create_immutable(name, bytes, &mut g).unwrap();
                }
            }
            target
                .acquire(&mut g)
                .unwrap()
                .create_immutable(data, b"staged bytes", &mut g)
                .unwrap();
            let source_roster = [
                RestoreLayoutMember {
                    name: RestoreLayoutName::StoreMeta,
                    bytes: b"source meta",
                },
                RestoreLayoutMember {
                    name: RestoreLayoutName::Current(Slot::A),
                    bytes: b"old slot",
                },
                RestoreLayoutMember {
                    name: RestoreLayoutName::Current(Slot::B),
                    bytes: b"current slot",
                },
                RestoreLayoutMember {
                    name: RestoreLayoutName::Member(wal),
                    bytes: b"wal physical bytes",
                },
            ];
            let target_roster = [RestoreLayoutMember {
                name: RestoreLayoutName::Member(data),
                bytes: b"staged bytes",
            }];
            let journal = LocalAuthorityJournal::provision(
                &authority.0,
                source.authority_endpoint(&mut g).unwrap(),
                target.authority_endpoint(&mut g).unwrap(),
                1,
                b"no writer",
                lineage,
                &mut g,
            )
            .unwrap();
            let mut guard = journal.acquire(1, b"no writer", &mut g).unwrap();
            let mut quiet = guard.acquire_quiescence(&mut g).unwrap();
            if mode >= 5 {
                let supplied = if mode == 5 {
                    &source_roster[..3]
                } else {
                    &source_roster[..]
                };
                let wrong = [RestoreLayoutMember {
                    name: RestoreLayoutName::Member(data),
                    bytes: b"wrong bytes!",
                }];
                let target_supplied = if mode == 6 {
                    &wrong[..]
                } else {
                    &target_roster[..]
                };
                assert!(quiet
                    .capture_closed_cut(supplied, target_supplied, &mut g)
                    .is_err());
                assert!(quiet.release_checked(&mut g).is_err());
                assert!(guard.release_checked(&mut g).is_err());
            } else {
                let mut cut = quiet
                    .capture_closed_cut(&source_roster, &target_roster, &mut g)
                    .unwrap();
                assert!(cut.recheck(&mut foreign).is_err());
                cut.recheck(&mut g).unwrap();
                let path = dst.0.join("data/prepared-data");
                match mode {
                    0 => {
                        cut.compare_append(1, b"no writer", 2, b"target prepared", &mut g)
                            .unwrap();
                        cut.release_checked(&mut g).unwrap();
                        quiet.release_checked(&mut g).unwrap();
                        guard.release_checked(&mut g).unwrap();
                    }
                    1 => {
                        fs::write(&path, b"wrong bytes!").unwrap();
                        assert!(cut
                            .compare_append(1, b"no writer", 2, b"target prepared", &mut g)
                            .is_err());
                        fs::write(&path, b"staged bytes").unwrap();
                        assert!(cut.release_checked(&mut g).is_err());
                        assert!(quiet.release_checked(&mut g).is_err());
                        assert!(guard.release_checked(&mut g).is_err());
                    }
                    2 => {
                        fs::remove_file(&path).unwrap();
                        fs::write(&path, b"staged bytes").unwrap();
                        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
                        assert!(cut
                            .compare_append(1, b"no writer", 2, b"target prepared", &mut g)
                            .is_err());
                        assert!(cut.release_checked(&mut g).is_err());
                        assert!(quiet.release_checked(&mut g).is_err());
                        assert!(guard.release_checked(&mut g).is_err());
                    }
                    3 => {
                        fs::write(dst.0.join("CURRENT.A"), b"extra").unwrap();
                        assert!(cut
                            .compare_append(1, b"no writer", 2, b"target prepared", &mut g)
                            .is_err());
                        fs::remove_file(dst.0.join("CURRENT.A")).unwrap();
                        assert!(cut.release_checked(&mut g).is_err());
                        assert!(quiet.release_checked(&mut g).is_err());
                        assert!(guard.release_checked(&mut g).is_err());
                    }
                    _ => {
                        drop(cut);
                        assert!(quiet.release_checked(&mut g).is_err());
                        assert!(guard.release_checked(&mut g).is_err());
                    }
                }
            }
            assert_eq!(
                authority.0.join("authority-00000000000000000002").exists(),
                mode == 0
            );
            journal.release_checked(&mut g).unwrap();
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            foreign.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    fn actual_authority_historical_witness_survives_successors_not_rewritten_chain() {
        for tamper in [false, true] {
            let src = TestPath::new();
            let dst = TestPath::new();
            let authority = TestPath::new();
            let bound = authority_test_bound();
            let ledger = ResourceLedger::new(bound);
            let foreign_ledger = ResourceLedger::new(bound);
            let mut foreign = foreign_ledger.admit(Estimate::known(bound)).unwrap();
            let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
            let source = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let target = FixtureRoot::provision(&dst.0, scope(), &mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let journal = LocalAuthorityJournal::provision(
                &authority.0,
                source.authority_endpoint(&mut g).unwrap(),
                target.authority_endpoint(&mut g).unwrap(),
                1,
                b"initial",
                lineage,
                &mut g,
            )
            .unwrap();
            let mut guard = journal.acquire(1, b"initial", &mut g).unwrap();
            guard
                .compare_append(1, b"initial", 2, b"first", &mut g)
                .unwrap();
            let witness = guard.retain_witness(&mut g).unwrap();
            assert!(journal
                .resolve_historical(&witness, 2, b"first", &mut g)
                .is_err());
            guard
                .compare_append(2, b"first", 3, b"later", &mut g)
                .unwrap();
            guard.release_checked(&mut g).unwrap();
            assert!(journal.resolve(2, b"first", &mut g).is_err());
            assert!(journal
                .resolve_historical(&witness, 2, b"other", &mut g)
                .is_err());
            assert!(journal
                .resolve_historical(&witness, 3, b"first", &mut g)
                .is_err());
            assert!(journal
                .resolve_historical(&witness, 2, b"first", &mut foreign)
                .is_err());
            journal
                .resolve_historical(&witness, 2, b"first", &mut g)
                .unwrap();
            if tamper {
                // Coordinated replacement repairs the next record's predecessor
                // identity. An ordinary complete-chain scan sees a valid local
                // chain, but retained independent original identity still refuses.
                let first = authority.0.join("authority-00000000000000000002");
                let later = authority.0.join("authority-00000000000000000003");
                let exact = fs::read(&first).unwrap();
                fs::remove_file(&first).unwrap();
                fs::write(&first, exact).unwrap();
                fs::set_permissions(&first, fs::Permissions::from_mode(0o400)).unwrap();
                let id = FileId::from(&fs::metadata(&first).unwrap());
                assert_ne!(id, witness.id);
                let old_later = fs::read(&later).unwrap();
                let mut rewritten = old_later.clone();
                rewritten[32..40].copy_from_slice(&id.dev.to_le_bytes());
                rewritten[40..48].copy_from_slice(&id.ino.to_le_bytes());
                fs::set_permissions(&later, fs::Permissions::from_mode(0o600)).unwrap();
                fs::write(&later, rewritten).unwrap();
                fs::set_permissions(&later, fs::Permissions::from_mode(0o400)).unwrap();
                journal
                    .acquire(3, b"later", &mut g)
                    .unwrap()
                    .release_checked(&mut g)
                    .unwrap();
                assert!(journal
                    .resolve_historical(&witness, 2, b"first", &mut g)
                    .is_err());
                assert!(witness.failed.load(Ordering::Acquire));
            }
            witness.release_checked(&g).unwrap();
            journal.release_checked(&mut g).unwrap();
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            foreign.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    fn actual_authority_journal_refuses_alias_foreign_torn_record_and_replacement() {
        for mode in 0..8 {
            let src = TestPath::new();
            let dst = TestPath::new();
            let authority = TestPath::new();
            let moved_root = TestPath::new();
            let bound = authority_test_bound();
            let ledger = ResourceLedger::new(bound);
            let foreign_ledger = ResourceLedger::new(bound);
            let mut foreign = foreign_ledger.admit(Estimate::known(bound)).unwrap();
            let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
            let source = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let target = FixtureRoot::provision(&dst.0, scope(), &mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            assert!(LocalAuthorityJournal::provision(
                &src.0.join("nested"),
                source.authority_endpoint(&mut g).unwrap(),
                target.authority_endpoint(&mut g).unwrap(),
                1,
                b"initial",
                lineage,
                &mut g
            )
            .is_err());
            assert!(LocalAuthorityJournal::provision(
                &authority.0,
                source.authority_endpoint(&mut g).unwrap(),
                source.authority_endpoint(&mut g).unwrap(),
                1,
                b"initial",
                lineage,
                &mut g
            )
            .is_err());
            let journal = LocalAuthorityJournal::provision(
                &authority.0,
                source.authority_endpoint(&mut g).unwrap(),
                target.authority_endpoint(&mut g).unwrap(),
                1,
                b"initial",
                lineage,
                &mut g,
            )
            .unwrap();
            assert!(journal.acquire(1, b"initial", &mut foreign).is_err());
            let mut guard = journal.acquire(1, b"initial", &mut g).unwrap();
            assert!(guard.recheck(&mut foreign).is_err());
            guard
                .compare_append(1, b"initial", 2, b"next", &mut g)
                .unwrap();
            let path = authority.0.join("authority-00000000000000000002");
            match mode {
                0 => {
                    fs::write(authority.0.join(AUTHORITY_PENDING), b"torn").unwrap();
                }
                1 => {
                    let bytes = fs::read(&path).unwrap();
                    fs::rename(&path, authority.0.join("moved")).unwrap();
                    fs::write(&path, bytes).unwrap();
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o400)).unwrap();
                    fs::remove_file(authority.0.join("moved")).unwrap();
                }
                2 => {
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
                    OpenOptions::new()
                        .write(true)
                        .open(&path)
                        .unwrap()
                        .set_len(32)
                        .unwrap();
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o400)).unwrap();
                }
                3 => {
                    fs::remove_file(&path).unwrap();
                }
                5 => {
                    guard
                        .compare_append(2, b"next", 3, b"last", &mut g)
                        .unwrap();
                    let bytes = fs::read(&path).unwrap();
                    fs::rename(&path, authority.0.join("old-predecessor")).unwrap();
                    fs::write(&path, bytes).unwrap();
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o400)).unwrap();
                    fs::remove_file(authority.0.join("old-predecessor")).unwrap();
                }
                6 => {
                    fs::rename(&authority.0, &moved_root.0).unwrap();
                    fs::create_dir(&authority.0).unwrap();
                }
                7 => {
                    fs::rename(&src.0, &moved_root.0).unwrap();
                    fs::create_dir(&src.0).unwrap();
                }
                _ => {}
            }
            if mode == 4 {
                guard.release_checked(&mut g).unwrap();
            } else {
                assert!(guard.recheck(&mut g).is_err());
                assert!(guard.release_checked(&mut g).is_err());
                assert!(journal
                    .resolve(
                        if mode == 5 { 3 } else { 2 },
                        if mode == 5 { b"last" } else { b"next" },
                        &mut g
                    )
                    .is_err());
            }
            if mode >= 6 {
                assert!(journal.release_checked(&mut g).is_err());
            } else {
                journal.release_checked(&mut g).unwrap();
            }
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            foreign.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            assert_eq!(foreign_ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
    }

    #[cfg(all(
        feature = "d1c-process-crash-verify",
        feature = "relocation-authority-fixture"
    ))]
    fn authority_id_text(ids: &[FileId]) -> String {
        ids.iter()
            .map(|id| format!("{}:{}", id.dev, id.ino))
            .collect::<Vec<_>>()
            .join(";")
    }
    #[cfg(all(
        feature = "d1c-process-crash-verify",
        feature = "relocation-authority-fixture"
    ))]
    fn authority_parse_ids(value: &str) -> Vec<FileId> {
        value
            .split(';')
            .map(|part| {
                let (dev, ino) = part.split_once(':').unwrap();
                FileId {
                    dev: dev.parse().unwrap(),
                    ino: ino.parse().unwrap(),
                }
            })
            .collect()
    }
    #[cfg(all(
        feature = "d1c-process-crash-verify",
        feature = "relocation-authority-fixture"
    ))]
    fn authority_test_endpoint<'p>(
        path: &'p Path,
        ids: &[FileId],
        g: &mut RequestGrant<'_>,
    ) -> AuthorityEndpoint<'p> {
        let parent = check_dir(path.parent().unwrap(), ids[0]).unwrap();
        let root = check_dir(path, ids[1]).unwrap();
        let endpoint = AuthorityEndpoint {
            path,
            parent,
            parent_id: ids[0],
            root,
            id: ids[1],
            parents: [ids[1], ids[3], ids[4], ids[5]],
            anchor: ids[2],
            scope: scope(),
        };
        endpoint.recheck(g).unwrap();
        endpoint
    }
    #[cfg(all(
        feature = "d1c-process-crash-verify",
        feature = "relocation-authority-fixture"
    ))]
    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    #[ignore = "private exact process child, no arbitrary journal adoption API"]
    fn authority_journal_process_child() {
        let source_path = std::env::var_os("SDB_AUTH_CHILD_SOURCE").unwrap();
        let target_path = std::env::var_os("SDB_AUTH_CHILD_TARGET").unwrap();
        let path = std::env::var_os("SDB_AUTH_CHILD_ROOT").unwrap();
        let ids = authority_parse_ids(&std::env::var("SDB_AUTH_CHILD_IDS").unwrap());
        let cut = std::env::var("SDB_AUTH_CHILD_CUT")
            .unwrap()
            .parse::<u8>()
            .unwrap();
        let path = Path::new(&path);
        let bound = authority_test_bound();
        let ledger = ResourceLedger::new(bound);
        let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
        let (mut g, _) = owner.split_attempt(owner.held()).unwrap();
        let source = authority_test_endpoint(Path::new(&source_path), &ids[..6], &mut g);
        let target = authority_test_endpoint(Path::new(&target_path), &ids[6..12], &mut g);
        let parent = check_dir(path.parent().unwrap(), ids[12]).unwrap();
        let root = check_dir(path, ids[13]).unwrap();
        let initial = read_authority_record(path, 1, (&[], None), &mut g).unwrap();
        assert_eq!(initial.id, ids[15]);
        assert_eq!(initial.payload.as_slice(), b"initial");
        let journal = LocalAuthorityJournal {
            path,
            parent,
            parent_id: ids[12],
            root,
            root_id: ids[13],
            anchor_id: ids[14],
            source,
            target,
            initial_generation: 1,
            initial_bytes: b"initial",
            initial_id: ids[15],
            initial,
            last_seen: std::sync::Mutex::new((1, ids[15])),
        };
        if cut == 0 {
            assert!(journal.acquire(1, b"initial", &mut g).is_err());
            std::process::exit(79);
        }
        if cut == 6 {
            let mut guard = journal.acquire(2, b"next", &mut g).unwrap();
            guard
                .compare_append(2, b"next", 3, b"later", &mut g)
                .unwrap();
            // Actual lost reply after complete verified successor.
            std::process::exit(78);
        }
        if cut == 7 {
            assert!(journal.acquire(2, b"next", &mut g).is_err());
            std::process::exit(79);
        }
        if cut == 8 {
            assert!(journal.source.lock_endpoint(&mut g).is_err());
            assert!(journal.target.lock_endpoint(&mut g).is_err());
            std::process::exit(79);
        }
        if cut == 9 {
            let mut guard = journal.acquire(4, b"no writer", &mut g).unwrap();
            let mut quiet = guard.acquire_quiescence(&mut g).unwrap();
            let source = [RestoreLayoutMember {
                name: RestoreLayoutName::Member(
                    Name::immutable(Parent::Wal, "process-cut").unwrap(),
                ),
                bytes: b"source wal cut",
            }];
            let target = [RestoreLayoutMember {
                name: RestoreLayoutName::Member(
                    Name::immutable(Parent::Data, "process-cut").unwrap(),
                ),
                bytes: b"target stage cut",
            }];
            let mut cut = quiet.capture_closed_cut(&source, &target, &mut g).unwrap();
            cut.compare_append(4, b"no writer", 5, b"target prepared", &mut g)
                .unwrap();
            // Three actual locks held through complete successor publication.
            std::process::exit(78);
        }
        let mut guard = journal.acquire(1, b"initial", &mut g).unwrap();
        guard
            .compare_append_inner(1, b"initial", 2, b"next", &mut g, Some(cut))
            .unwrap();
        if cut == 5 {
            std::process::exit(78);
        }
        panic!("actual selected authority interruption not reached");
    }
    #[cfg(all(
        feature = "d1c-process-crash-verify",
        feature = "relocation-authority-fixture"
    ))]
    #[cfg(feature = "relocation-authority-fixture")]
    #[test]
    #[ignore = "separate serial actual process controller avoids transient inherited lock contention"]
    fn authority_journal_real_process_restart_and_contender() {
        for cut in 1..=5 {
            let src = TestPath::new();
            let dst = TestPath::new();
            let authority = TestPath::new();
            let bound = authority_test_bound();
            let ledger = ResourceLedger::new(bound);
            let mut owner = ledger.admit(Estimate::known(bound)).unwrap();
            let mut source = FixtureRoot::provision(&src.0, scope(), &mut owner).unwrap();
            let mut target = FixtureRoot::provision(&dst.0, scope(), &mut owner).unwrap();
            let (mut g, lineage) = owner.split_attempt(owner.held()).unwrap();
            let source_name = Name::immutable(Parent::Wal, "process-cut").unwrap();
            let target_name = Name::immutable(Parent::Data, "process-cut").unwrap();
            source
                .acquire(&mut g)
                .unwrap()
                .create_immutable(source_name, b"source wal cut", &mut g)
                .unwrap();
            target
                .acquire(&mut g)
                .unwrap()
                .create_immutable(target_name, b"target stage cut", &mut g)
                .unwrap();
            let (original_source, original_source_id) =
                checked_file(&src.0.join("wal/process-cut"), false).unwrap();
            let (original_target, original_target_id) =
                checked_file(&dst.0.join("data/process-cut"), false).unwrap();
            let source_roster = [RestoreLayoutMember {
                name: RestoreLayoutName::Member(source_name),
                bytes: b"source wal cut",
            }];
            let target_roster = [RestoreLayoutMember {
                name: RestoreLayoutName::Member(target_name),
                bytes: b"target stage cut",
            }];
            let source_fence = source.acquire(&mut g).unwrap();
            let original_cut = source_fence
                .capture_original_cut(&source_roster, &mut g)
                .unwrap();
            let prior = source_fence.root_witness();
            source_fence.release_read_checked(prior, &mut g).unwrap();
            let journal = LocalAuthorityJournal::provision(
                &authority.0,
                source.authority_endpoint(&mut g).unwrap(),
                target.authority_endpoint(&mut g).unwrap(),
                1,
                b"initial",
                lineage,
                &mut g,
            )
            .unwrap();
            let ids = authority_id_text(&[
                journal.source.parent_id,
                journal.source.id,
                journal.source.anchor,
                journal.source.parents[1],
                journal.source.parents[2],
                journal.source.parents[3],
                journal.target.parent_id,
                journal.target.id,
                journal.target.anchor,
                journal.target.parents[1],
                journal.target.parents[2],
                journal.target.parents[3],
                journal.parent_id,
                journal.root_id,
                journal.anchor_id,
                journal.initial_id,
            ]);
            let child = |cut: u8| {
                std::process::Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--ignored",
                        "--exact",
                        "filesystem::tests::authority_journal_process_child",
                    ])
                    .env("SDB_AUTH_CHILD_SOURCE", &src.0)
                    .env("SDB_AUTH_CHILD_TARGET", &dst.0)
                    .env("SDB_AUTH_CHILD_ROOT", &authority.0)
                    .env("SDB_AUTH_CHILD_IDS", &ids)
                    .env("SDB_AUTH_CHILD_CUT", cut.to_string())
                    .status()
                    .unwrap()
                    .code()
            };
            let guard = journal.acquire(1, b"initial", &mut g).unwrap();
            assert_eq!(child(0), Some(79)); // actual independent process contender refuses
            guard.release_checked(&mut g).unwrap();
            assert_eq!(child(cut), Some(78));
            let pending = authority.0.join(AUTHORITY_PENDING);
            let next = authority.0.join("authority-00000000000000000002");
            if cut < 4 {
                assert!(pending.exists());
                if cut == 1 {
                    assert_eq!(fs::read(&pending).unwrap(), AUTHORITY_RECORD_MAGIC);
                }
                if cut == 3 {
                    assert_eq!(fs::metadata(&next).unwrap().nlink(), 2);
                }
                assert!(journal.resolve(2, b"next", &mut g).is_err());
                assert!(journal.acquire(1, b"initial", &mut g).is_err());
            } else {
                assert!(!pending.exists());
                assert!(journal.resolve(2, b"wrong", &mut g).is_err());
                let guard = journal.resolve(2, b"next", &mut g).unwrap();
                assert_eq!(guard.bytes(), b"next");
                let witness = guard.retain_witness(&mut g).unwrap();
                assert_eq!(child(7), Some(79));
                guard.release_checked(&mut g).unwrap();
                assert!(journal.acquire(1, b"initial", &mut g).is_err());
                assert_eq!(child(6), Some(78));
                // Original parent retains the earlier witnessed operation while
                // an independent process completes a later original successor.
                assert!(journal.resolve(2, b"next", &mut g).is_err());
                journal
                    .resolve_historical(&witness, 2, b"next", &mut g)
                    .unwrap();
                assert!(journal
                    .resolve_historical(&witness, 2, b"wrong", &mut g)
                    .is_err());
                let mut current = journal.resolve(3, b"later", &mut g).unwrap();
                let mut quiet = current.acquire_quiescence(&mut g).unwrap();
                assert_eq!(child(8), Some(79));
                quiet
                    .compare_append(3, b"later", 4, b"no writer", &mut g)
                    .unwrap();
                quiet.release_checked(&mut g).unwrap();
                let predecessor = current.retain_witness(&mut g).unwrap();
                current.release_checked(&mut g).unwrap();
                assert_eq!(child(9), Some(78));
                assert!(journal.resolve(4, b"no writer", &mut g).is_err());
                journal
                    .resolve_historical(&predecessor, 4, b"no writer", &mut g)
                    .unwrap();
                journal
                    .resolve_historical(&witness, 2, b"next", &mut g)
                    .unwrap();
                let mut prepared = journal.resolve(5, b"target prepared", &mut g).unwrap();
                prepared.recheck_source_cut(&original_cut, &mut g).unwrap();
                let mut quiet = prepared.acquire_quiescence(&mut g).unwrap();
                quiet.recheck_source_cut(&original_cut, &mut g).unwrap();
                assert_eq!(child(8), Some(79));
                let physical_cut = quiet
                    .capture_closed_cut(&source_roster, &target_roster, &mut g)
                    .unwrap();
                physical_cut.recheck(&mut g).unwrap();
                assert_eq!(
                    physical_cut.source.as_ref().unwrap().members.as_slice()[0].id,
                    original_source_id
                );
                assert_eq!(
                    physical_cut.target.as_ref().unwrap().members.as_slice()[0].id,
                    original_target_id
                );
                assert_eq!(
                    FileId::from(&original_source.metadata().unwrap()),
                    original_source_id
                );
                assert_eq!(
                    FileId::from(&original_target.metadata().unwrap()),
                    original_target_id
                );
                physical_cut.release_checked(&mut g).unwrap();
                quiet.release_checked(&mut g).unwrap();
                prepared.release_checked(&mut g).unwrap();
                let guard = journal.acquire(5, b"target prepared", &mut g).unwrap();
                let original_path = src.0.join("wal/process-cut");
                if cut == 4 {
                    let alias = src.0.join("wal/process-cut-alias");
                    fs::hard_link(&original_path, &alias).unwrap();
                    assert!(guard.recheck_source_cut(&original_cut, &mut g).is_err());
                    fs::remove_file(alias).unwrap();
                } else {
                    let old = fs::read(&original_path).unwrap();
                    fs::remove_file(&original_path).unwrap();
                    fs::write(&original_path, old).unwrap();
                    fs::set_permissions(&original_path, fs::Permissions::from_mode(0o600)).unwrap();
                    assert!(guard.recheck_source_cut(&original_cut, &mut g).is_err());
                }
                assert!(guard.release_checked(&mut g).is_err());
                let guard = journal.acquire(5, b"target prepared", &mut g).unwrap();
                assert!(guard.recheck_source_cut(&original_cut, &mut g).is_err());
                guard.release_checked(&mut g).unwrap();
                predecessor.release_checked(&g).unwrap();
                witness.release_checked(&g).unwrap();
            }
            original_cut.release_checked(&g).unwrap();
            journal.release_checked(&mut g).unwrap();
            g.release_checked().unwrap();
            owner.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
        }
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
