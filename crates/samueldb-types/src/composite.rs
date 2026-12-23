//! COLLECTION-LOCAL1 tuple, exact case union and Integer set only.
#[cfg(feature = "types-collection-local1")]
use crate::{
    array::{ordinal, release_values, scalar},
    compare_keys, validate_key, DeclaredType, TypeDescriptor, TypeRole, Value,
};
#[cfg(feature = "types-collection-local1")]
use core::cmp::Ordering;
#[cfg(feature = "types-collection-local1")]
use samueldb_core::{ChargedBuffer, RequestGrant};
#[cfg(feature = "types-collection-local1")]
use samueldb_error::Result;
#[cfg(feature = "types-collection-local1")]
use samueldb_numeric::BigInt;
#[cfg(feature = "types-collection-local1")]
type Buf<'a, T> = ChargedBuffer<'a, Vec<T>>;
#[cfg(feature = "types-collection-local1")]
struct Tuple<'s, 'a> {
    descriptors: &'s [TypeDescriptor],
    values: Buf<'a, Value<'a>>,
}
#[cfg(feature = "types-collection-local1")]
impl<'s, 'a> Tuple<'s, 'a> {
    fn new(
        desc: &'s [TypeDescriptor],
        input: &[Value<'_>],
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        if desc.len() != input.len() {
            return Err(crate::invalid());
        }
        for (d, v) in desc.iter().zip(input) {
            ck()?;
            scalar(*d, v, g)?;
            if desc
                .first()
                .is_some_and(|first| first.context() != d.context())
            {
                return Err(crate::invalid());
            }
        }
        let mut values = g.try_retained_vector(crate::units(input.len())?)?;
        let staged = (|| {
            for v in input {
                ck()?;
                let copy = v.copy_charged(g)?;
                if let Err(v) = values.try_push_owned(copy) {
                    v.release_checked()?;
                    return Err(crate::exhausted());
                }
            }
            ck()
        })();
        if let Err(e) = staged {
            release_values(values)?;
            return Err(e);
        }
        Ok(Self {
            descriptors: desc,
            values,
        })
    }
    fn get(
        &self,
        i: &BigInt<'_>,
        g: &mut RequestGrant<'_>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<&Value<'a>> {
        ck()?;
        let i = ordinal(i, self.values.as_slice().len(), g)?;
        let v = &self.values.as_slice()[i];
        scalar(self.descriptors[i], v, g)?;
        ck()?;
        Ok(v)
    }
    fn release_checked(self) -> Result<()> {
        release_values(self.values)
    }
}
#[cfg(feature = "types-collection-local1")]
struct Case {
    identity: [u8; 16],
    descriptor: TypeDescriptor,
}
#[cfg(feature = "types-collection-local1")]
struct Union<'s, 'a> {
    case: &'s Case,
    payload: Value<'a>,
}
#[cfg(feature = "types-collection-local1")]
impl<'s, 'a> Union<'s, 'a> {
    fn new(
        cases: &'s [Case],
        id: [u8; 16],
        v: &Value<'_>,
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        let mut case = None;
        for (i, c) in cases.iter().enumerate() {
            ck()?;
            g.consume_work(1)?;
            if c.identity == [0; 16]
                || c.descriptor.role() == TypeRole::Key
                || cases
                    .first()
                    .is_some_and(|first| first.descriptor.context() != c.descriptor.context())
            {
                return Err(crate::invalid());
            }
            for p in &cases[..i] {
                g.consume_work(1)?;
                if p.identity == c.identity {
                    return Err(crate::invalid());
                }
            }
            if c.identity == id {
                case = Some(c)
            }
        }
        let case = case.ok_or_else(crate::invalid)?;
        scalar(case.descriptor, v, g)?;
        let payload = v.copy_charged(g)?;
        if let Err(e) = ck() {
            payload.release_checked()?;
            return Err(e);
        }
        Ok(Self { case, payload })
    }
    fn get(
        &self,
        g: &mut RequestGrant<'_>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<([u8; 16], &Value<'a>)> {
        ck()?;
        scalar(self.case.descriptor, &self.payload, g)?;
        ck()?;
        Ok((self.case.identity, &self.payload))
    }
    fn release_checked(self) -> Result<()> {
        self.payload.release_checked()
    }
}
#[cfg(feature = "types-collection-local1")]
struct SetInt<'a> {
    descriptor: TypeDescriptor,
    values: Buf<'a, Value<'a>>,
}
#[cfg(feature = "types-collection-local1")]
fn search(
    desc: TypeDescriptor,
    values: &[Value<'_>],
    v: &Value<'_>,
    g: &mut RequestGrant<'_>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<core::result::Result<usize, usize>> {
    let mut lo = 0;
    let mut hi = values.len();
    while lo < hi {
        ck()?;
        g.consume_work(1)?;
        let mid = lo + (hi - lo) / 2;
        match compare_keys(desc, &values[mid], v, g)? {
            Ordering::Equal => return Ok(Ok(mid)),
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => hi = mid,
        }
    }
    Ok(Err(lo))
}
#[cfg(feature = "types-collection-local1")]
impl<'a> SetInt<'a> {
    fn new(
        desc: TypeDescriptor,
        input: &[Value<'_>],
        g: &mut RequestGrant<'a>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<Self> {
        ck()?;
        if desc.role() != TypeRole::Key || desc.declared() != DeclaredType::Integer {
            return Err(crate::unsupported());
        }
        for v in input {
            ck()?;
            g.consume_work(1)?;
            validate_key(desc, v)?
        }
        let mut values = g.try_retained_vector(crate::units(input.len())?)?;
        let staged = (|| {
            for v in input {
                let i = search(desc, values.as_slice(), v, g, ck)?
                    .err()
                    .ok_or_else(crate::invalid)?;
                g.consume_work(crate::units(values.as_slice().len() - i)?)?;
                let copy = v.copy_charged(g)?;
                if let Err(v) = values.try_push_owned(copy) {
                    v.release_checked()?;
                    return Err(crate::exhausted());
                }
                values.as_mut_slice()[i..].rotate_right(1);
            }
            ck()
        })();
        if let Err(e) = staged {
            release_values(values)?;
            return Err(e);
        }
        Ok(Self {
            descriptor: desc,
            values,
        })
    }
    fn contains(
        &self,
        v: &Value<'_>,
        g: &mut RequestGrant<'_>,
        ck: &mut impl FnMut() -> Result<()>,
    ) -> Result<bool> {
        ck()?;
        g.consume_work(1)?;
        validate_key(self.descriptor, v)?;
        let result = search(self.descriptor, self.values.as_slice(), v, g, ck)?.is_ok();
        ck()?;
        Ok(result)
    }
    fn release_checked(self) -> Result<()> {
        release_values(self.values)
    }
}

#[cfg(feature = "doc1-typed")]
pub(super) mod doc {
    use crate::{
        validate_value, CheckedText, Presence, TypeContext, TypeDescriptor, TypeRole, Value,
    };
    use samueldb_core::{ChargedBuffer, RequestGrant};
    use samueldb_error::Result;
    use samueldb_numeric::BigInt;
    type Buf<'a, T> = ChargedBuffer<'a, Vec<T>>;
    pub struct DocMemberInput<'s, 'a> {
        pub name: &'s CheckedText<'a>,
        pub child: usize,
        pub optional: bool,
    }
    pub enum DocDescInputKind<'s, 'a> {
        Scalar(TypeDescriptor),
        Object(&'s [DocMemberInput<'s, 'a>]),
        Seq(usize),
    }
    pub struct DocDescInput<'s, 'a> {
        pub nullable: bool,
        pub kind: DocDescInputKind<'s, 'a>,
    }
    struct DescMember<'a> {
        name: CheckedText<'a>,
        child: usize,
        optional: bool,
    }
    enum DescKind<'a> {
        Scalar(TypeDescriptor),
        Object(Buf<'a, DescMember<'a>>),
        Seq(usize),
    }
    struct DescNode<'a> {
        nullable: bool,
        kind: DescKind<'a>,
    }
    pub struct DocDescriptor<'a> {
        context: TypeContext,
        nodes: Buf<'a, DescNode<'a>>,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum DocKind {
        Scalar,
        Object,
        Seq,
    }
    #[derive(Clone, Copy)]
    pub struct DocDescView<'v, 'a> {
        owner: &'v DocDescriptor<'a>,
        index: usize,
    }
    pub struct MemberDecl<'v, 'a> {
        pub optional: bool,
        pub child: DocDescView<'v, 'a>,
    }

    fn invalid() -> samueldb_error::G1vError {
        crate::invalid()
    }
    fn release_desc_members(mut m: Buf<'_, DescMember<'_>>) -> Result<()> {
        let mut result = Ok(());
        while let Some(v) = m.swap_remove_owned(0) {
            result = result.and(v.name.release_checked())
        }
        result.and(m.release_checked())
    }
    fn release_desc_node(v: DescNode<'_>) -> Result<()> {
        match v.kind {
            DescKind::Object(v) => release_desc_members(v),
            _ => Ok(()),
        }
    }
    fn release_desc_nodes(mut b: Buf<'_, DescNode<'_>>) -> Result<()> {
        let mut result = Ok(());
        while let Some(v) = b.swap_remove_owned(0) {
            result = result.and(release_desc_node(v))
        }
        result.and(b.release_checked())
    }
    fn counts<'a>(n: usize, g: &mut RequestGrant<'a>) -> Result<Buf<'a, u64>> {
        let mut out = g.try_retained_vector(crate::units(n)?)?;
        g.consume_work(crate::units(n)?)?;
        for _ in 0..n {
            out.try_push(0)?
        }
        Ok(out)
    }
    fn edge(
        links: &mut Buf<'_, u64>,
        parent: usize,
        child: usize,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        g.consume_work(1)?;
        if child >= parent {
            return Err(invalid());
        }
        let c = links.as_mut_slice().get_mut(child).ok_or_else(invalid)?;
        *c = c.checked_add(1).ok_or_else(crate::exhausted)?;
        Ok(())
    }
    fn reachability(links: &Buf<'_, u64>, tree: bool, g: &mut RequestGrant<'_>) -> Result<()> {
        let (root, rest) = links.as_slice().split_last().ok_or_else(invalid)?;
        g.consume_work(crate::units(links.as_slice().len())?)?;
        if *root != 0 || rest.iter().any(|&n| n == 0 || (tree && n != 1)) {
            return Err(invalid());
        }
        Ok(())
    }
    impl<'a> DocDescriptor<'a> {
        pub fn new(
            context: TypeContext,
            input: &[DocDescInput<'_, '_>],
            g: &mut RequestGrant<'a>,
            ck: &mut impl FnMut() -> Result<()>,
        ) -> Result<Self> {
            ck()?;
            if input.is_empty() || !context.is_volatile() {
                return Err(invalid());
            }
            let mut links = counts(input.len(), g)?;
            let mut nodes = g.try_retained_vector(crate::units(input.len())?)?;
            let staged = (|| {
                for (i, node) in input.iter().enumerate() {
                    ck()?;
                    g.consume_work(1)?;
                    let kind = match &node.kind {
                        DocDescInputKind::Scalar(d) => {
                            if d.context() != context
                                || d.role() == TypeRole::Key
                                || d.allows_null() != node.nullable
                            {
                                return Err(invalid());
                            }
                            DescKind::Scalar(*d)
                        }
                        DocDescInputKind::Seq(child) => {
                            edge(&mut links, i, *child, g)?;
                            DescKind::Seq(*child)
                        }
                        DocDescInputKind::Object(members) => {
                            let mut values = g.try_retained_vector(crate::units(members.len())?)?;
                            let filled = (|| {
                                let mut prev: Option<&CheckedText<'_>> = None;
                                for member in *members {
                                    ck()?;
                                    edge(&mut links, i, member.child, g)?;
                                    if let Some(p) = prev {
                                        g.consume_work(crate::units(
                                            p.as_bytes().len().min(member.name.as_bytes().len()),
                                        )?)?;
                                        if p.as_bytes() >= member.name.as_bytes() {
                                            return Err(invalid());
                                        }
                                    }
                                    prev = Some(member.name);
                                    let name = member.name.copy_charged(g)?;
                                    if let Err(v) = values.try_push_owned(DescMember {
                                        name,
                                        child: member.child,
                                        optional: member.optional,
                                    }) {
                                        v.name.release_checked()?;
                                        return Err(crate::exhausted());
                                    }
                                }
                                Ok(())
                            })();
                            if let Err(e) = filled {
                                release_desc_members(values)?;
                                return Err(e);
                            }
                            DescKind::Object(values)
                        }
                    };
                    if let Err(v) = nodes.try_push_owned(DescNode {
                        nullable: node.nullable,
                        kind,
                    }) {
                        release_desc_node(v)?;
                        return Err(crate::exhausted());
                    }
                }
                reachability(&links, false, g)?;
                ck()
            })();
            let settled = links.release_checked();
            if let Err(e) = staged.and(settled) {
                release_desc_nodes(nodes)?;
                return Err(e);
            }
            Ok(Self { context, nodes })
        }
        pub fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
            self.nodes.same_ledger(g)
        }
        pub fn context(&self) -> TypeContext {
            self.context
        }
        pub fn root(&self) -> DocDescView<'_, 'a> {
            DocDescView {
                owner: self,
                index: self.nodes.as_slice().len() - 1,
            }
        }
        pub fn release_checked(self) -> Result<()> {
            release_desc_nodes(self.nodes)
        }
    }
    impl<'v, 'a> DocDescView<'v, 'a> {
        fn node(self) -> &'v DescNode<'a> {
            &self.owner.nodes.as_slice()[self.index]
        }
        pub fn kind(self) -> DocKind {
            match &self.node().kind {
                DescKind::Scalar(_) => DocKind::Scalar,
                DescKind::Object(_) => DocKind::Object,
                DescKind::Seq(_) => DocKind::Seq,
            }
        }
        pub fn nullable(self) -> bool {
            self.node().nullable
        }
        pub fn member_decl(
            self,
            name: &CheckedText<'_>,
            g: &mut RequestGrant<'_>,
        ) -> Result<Option<MemberDecl<'v, 'a>>> {
            g.consume_work(1)?;
            let DescKind::Object(m) = &self.node().kind else {
                return Err(invalid());
            };
            match crate::map::doc_find(m.as_slice(), name, |v| &v.name, g)? {
                Ok(i) => {
                    let v = &m.as_slice()[i];
                    Ok(Some(MemberDecl {
                        optional: v.optional,
                        child: Self {
                            owner: self.owner,
                            index: v.child,
                        },
                    }))
                }
                Err(_) => Ok(None),
            }
        }
        pub fn seq_child(self, g: &mut RequestGrant<'_>) -> Result<Self> {
            g.consume_work(1)?;
            let DescKind::Seq(child) = self.node().kind else {
                return Err(invalid());
            };
            Ok(Self {
                owner: self.owner,
                index: child,
            })
        }
        /// Exact descriptor-only Index admissibility. No value traversal
        /// or fabricated native ordinal, even behind a missing ancestor.
        pub fn index_decl(self, index: &BigInt<'_>, g: &mut RequestGrant<'_>) -> Result<Self> {
            crate::array::doc_validate_index(index, g)?;
            self.seq_child(g)
        }
        /// Validate a complete typed replacement independently from presence
        /// or mutation ordering. Only descriptor-qualified scalar slots.
        pub fn validate_scalar_replacement(
            self,
            value: &Value<'_>,
            g: &mut RequestGrant<'_>,
        ) -> Result<()> {
            g.consume_work(1)?;
            let node = self.node();
            let DescKind::Scalar(ty) = node.kind else {
                return Err(invalid());
            };
            if matches!(value, Value::Null) && !node.nullable {
                return Err(invalid());
            }
            validate_value(ty, value)
        }
        pub fn same_descriptor(self, other: Self) -> bool {
            core::ptr::eq(self.owner, other.owner) && self.index == other.index
        }
    }

    pub struct DocObjectInput<'s, 'a> {
        pub name: &'s CheckedText<'a>,
        pub child: usize,
    }
    pub enum DocNodeState<'s, 'a> {
        Null,
        Scalar(&'s Value<'a>),
        Object(&'s [DocObjectInput<'s, 'a>]),
        Seq(&'s [usize]),
    }
    pub struct DocNodeInput<'s, 'a> {
        pub descriptor: usize,
        pub state: DocNodeState<'s, 'a>,
    }
    struct ObjectMember<'a> {
        name: CheckedText<'a>,
        child: usize,
    }
    enum NodeKind<'a> {
        Null,
        Scalar(Value<'a>),
        Object(Buf<'a, ObjectMember<'a>>),
        Seq(Buf<'a, usize>),
    }
    struct Node<'a> {
        descriptor: usize,
        kind: NodeKind<'a>,
    }
    pub struct DocValue<'d, 'a> {
        descriptor: &'d DocDescriptor<'a>,
        nodes: Buf<'a, Node<'a>>,
    }
    #[derive(Clone, Copy)]
    pub struct DocView<'v, 'a> {
        descriptor: &'v DocDescriptor<'a>,
        nodes: &'v [Node<'a>],
        index: usize,
    }
    pub enum DocState<'v, 'a> {
        Null,
        Scalar(&'v Value<'a>),
        Object,
        Seq,
    }
    fn release_members(mut values: Buf<'_, ObjectMember<'_>>) -> Result<()> {
        let mut result = Ok(());
        while let Some(v) = values.swap_remove_owned(0) {
            result = result.and(v.name.release_checked())
        }
        result.and(values.release_checked())
    }
    fn release_node(n: Node<'_>) -> Result<()> {
        match n.kind {
            NodeKind::Null => Ok(()),
            NodeKind::Scalar(v) => v.release_checked(),
            NodeKind::Object(v) => release_members(v),
            NodeKind::Seq(v) => v.release_checked(),
        }
    }
    fn release_nodes(mut n: Buf<'_, Node<'_>>) -> Result<()> {
        let mut result = Ok(());
        while let Some(v) = n.swap_remove_owned(0) {
            result = result.and(release_node(v))
        }
        result.and(n.release_checked())
    }
    fn check_child(
        nodes: &[Node<'_>],
        links: &mut Buf<'_, u64>,
        parent: usize,
        child: usize,
        expected: usize,
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        edge(links, parent, child, g)?;
        if nodes.get(child).ok_or_else(invalid)?.descriptor != expected {
            return Err(invalid());
        }
        Ok(())
    }
    fn required(
        m: &[DescMember<'_>],
        v: &[ObjectMember<'_>],
        g: &mut RequestGrant<'_>,
    ) -> Result<()> {
        let mut pos = 0usize;
        for d in m {
            g.consume_work(1)?;
            if let Some(actual) = v.get(pos) {
                g.consume_work(crate::units(
                    actual.name.as_bytes().len().min(d.name.as_bytes().len()),
                )?)?;
                if actual.name.as_bytes() == d.name.as_bytes() {
                    pos += 1;
                    continue;
                }
            }
            if !d.optional {
                return Err(invalid());
            }
        }
        if pos != v.len() {
            return Err(invalid());
        }
        Ok(())
    }
    impl<'d, 'a> DocValue<'d, 'a> {
        pub fn new(
            descriptor: &'d DocDescriptor<'a>,
            input: &[DocNodeInput<'_, '_>],
            g: &mut RequestGrant<'a>,
            ck: &mut impl FnMut() -> Result<()>,
        ) -> Result<Self> {
            ck()?;
            if input.is_empty() || !descriptor.nodes.same_ledger(g) {
                return Err(invalid());
            }
            if input.last().ok_or_else(invalid)?.descriptor != descriptor.nodes.as_slice().len() - 1
            {
                return Err(invalid());
            }
            let mut links = counts(input.len(), g)?;
            let mut nodes = g.try_retained_vector(crate::units(input.len())?)?;
            let staged = (|| {
                for (i, node) in input.iter().enumerate() {
                    ck()?;
                    g.consume_work(1)?;
                    let d = descriptor
                        .nodes
                        .as_slice()
                        .get(node.descriptor)
                        .ok_or_else(invalid)?;
                    let kind = match (&node.state, &d.kind) {
                        (DocNodeState::Null, _) if d.nullable => NodeKind::Null,
                        (DocNodeState::Scalar(value), DescKind::Scalar(ty)) => {
                            if matches!(value, Value::Null) {
                                return Err(invalid());
                            }
                            validate_value(*ty, value)?;
                            NodeKind::Scalar(value.copy_charged(g)?)
                        }
                        (DocNodeState::Seq(children), DescKind::Seq(child_desc)) => {
                            let mut seq = g.try_retained_vector(crate::units(children.len())?)?;
                            let filled = (|| {
                                for &child in *children {
                                    ck()?;
                                    check_child(
                                        nodes.as_slice(),
                                        &mut links,
                                        i,
                                        child,
                                        *child_desc,
                                        g,
                                    )?;
                                    seq.try_push(child)?
                                }
                                Ok(())
                            })();
                            if let Err(e) = filled {
                                seq.release_checked()?;
                                return Err(e);
                            }
                            NodeKind::Seq(seq)
                        }
                        (DocNodeState::Object(input), DescKind::Object(members)) => {
                            let mut values = g.try_retained_vector(crate::units(input.len())?)?;
                            let filled = (|| {
                                for member in *input {
                                    ck()?;
                                    let declared = crate::map::doc_find(
                                        members.as_slice(),
                                        member.name,
                                        |v| &v.name,
                                        g,
                                    )?
                                    .ok()
                                    .ok_or_else(invalid)?;
                                    check_child(
                                        nodes.as_slice(),
                                        &mut links,
                                        i,
                                        member.child,
                                        members.as_slice()[declared].child,
                                        g,
                                    )?;
                                    let pos = crate::map::doc_find(
                                        values.as_slice(),
                                        member.name,
                                        |v: &ObjectMember<'_>| &v.name,
                                        g,
                                    )?
                                    .err()
                                    .ok_or_else(invalid)?;
                                    g.consume_work(crate::units(values.as_slice().len() - pos)?)?;
                                    let name = member.name.copy_charged(g)?;
                                    if let Err(v) = values.try_push_owned(ObjectMember {
                                        name,
                                        child: member.child,
                                    }) {
                                        v.name.release_checked()?;
                                        return Err(crate::exhausted());
                                    }
                                    values.as_mut_slice()[pos..].rotate_right(1);
                                }
                                required(members.as_slice(), values.as_slice(), g)
                            })();
                            if let Err(e) = filled {
                                release_members(values)?;
                                return Err(e);
                            }
                            NodeKind::Object(values)
                        }
                        _ => return Err(invalid()),
                    };
                    if let Err(v) = nodes.try_push_owned(Node {
                        descriptor: node.descriptor,
                        kind,
                    }) {
                        release_node(v)?;
                        return Err(crate::exhausted());
                    }
                }
                reachability(&links, true, g)?;
                ck()
            })();
            let settled = links.release_checked();
            if let Err(e) = staged.and(settled) {
                release_nodes(nodes)?;
                return Err(e);
            }
            Ok(Self { descriptor, nodes })
        }
        pub fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
            self.descriptor.same_ledger(g) && self.nodes.same_ledger(g)
        }
        pub fn matches_descriptor(&self, d: &DocDescriptor<'a>) -> bool {
            core::ptr::eq(self.descriptor, d)
        }
        pub fn root(&self) -> DocView<'_, 'a> {
            DocView {
                descriptor: self.descriptor,
                nodes: self.nodes.as_slice(),
                index: self.nodes.as_slice().len() - 1,
            }
        }
        pub fn release_checked(self) -> Result<()> {
            release_nodes(self.nodes)
        }
        pub fn clone_owned(
            &self,
            g: &mut RequestGrant<'a>,
            ck: &mut impl FnMut() -> Result<()>,
        ) -> Result<Self> {
            self.rebuild_scalar_slots(&[], g, ck)
        }
        /// Complete structural reconstruction on exact borrowed original
        /// terminal views. The caller owns path selection, permission,
        /// operation ordering and publication; no path or write API here.
        pub fn rebuild_scalar_slots(
            &self,
            replacements: &[(DocView<'_, 'a>, &Value<'_>)],
            g: &mut RequestGrant<'a>,
            ck: &mut impl FnMut() -> Result<()>,
        ) -> Result<Self> {
            ck()?;
            if !self.descriptor.nodes.same_ledger(g) {
                return Err(invalid());
            }
            // Validate every replacement, including exact original view
            // provenance, declared scalar role and unique target, before
            // acquiring a new result arena.
            for (i, (view, value)) in replacements.iter().enumerate() {
                ck()?;
                g.consume_work(1)?;
                if !core::ptr::eq(view.descriptor, self.descriptor)
                    || !core::ptr::eq(view.nodes, self.nodes.as_slice())
                {
                    return Err(invalid());
                }
                view.descriptor().validate_scalar_replacement(value, g)?;
                for (prior, _) in &replacements[..i] {
                    g.consume_work(1)?;
                    if view.same_node(*prior) {
                        return Err(invalid());
                    }
                }
            }
            let mut nodes = g.try_retained_vector(crate::units(self.nodes.as_slice().len())?)?;
            let staged = (|| {
                for (index, node) in self.nodes.as_slice().iter().enumerate() {
                    ck()?;
                    g.consume_work(1)?;
                    let mut replacement = None;
                    for (view, value) in replacements {
                        g.consume_work(1)?;
                        if view.index == index {
                            replacement = Some(*value);
                            break;
                        }
                    }
                    let kind = if let Some(value) = replacement {
                        if matches!(value, Value::Null) {
                            NodeKind::Null
                        } else {
                            NodeKind::Scalar(value.copy_charged(g)?)
                        }
                    } else {
                        match &node.kind {
                            NodeKind::Null => NodeKind::Null,
                            NodeKind::Scalar(v) => NodeKind::Scalar(v.copy_charged(g)?),
                            NodeKind::Seq(s) => {
                                let mut copy =
                                    g.try_retained_vector(crate::units(s.as_slice().len())?)?;
                                for &i in s.as_slice() {
                                    ck()?;
                                    g.consume_work(1)?;
                                    copy.try_push(i)?
                                }
                                NodeKind::Seq(copy)
                            }
                            NodeKind::Object(o) => {
                                let mut values =
                                    g.try_retained_vector(crate::units(o.as_slice().len())?)?;
                                let result = (|| {
                                    for v in o.as_slice() {
                                        ck()?;
                                        let name = v.name.copy_charged(g)?;
                                        if let Err(v) = values.try_push_owned(ObjectMember {
                                            name,
                                            child: v.child,
                                        }) {
                                            v.name.release_checked()?;
                                            return Err(crate::exhausted());
                                        }
                                    }
                                    Ok(())
                                })();
                                if let Err(e) = result {
                                    release_members(values)?;
                                    return Err(e);
                                }
                                NodeKind::Object(values)
                            }
                        }
                    };
                    if let Err(v) = nodes.try_push_owned(Node {
                        descriptor: node.descriptor,
                        kind,
                    }) {
                        release_node(v)?;
                        return Err(crate::exhausted());
                    }
                }
                ck()
            })();
            if let Err(e) = staged {
                release_nodes(nodes)?;
                return Err(e);
            }
            Ok(Self {
                descriptor: self.descriptor,
                nodes,
            })
        }
    }
    impl<'v, 'a> DocView<'v, 'a> {
        fn node(self) -> &'v Node<'a> {
            &self.nodes[self.index]
        }
        /// Exact original tree-and-node identity; no exposed arena ordinal.
        pub fn same_node(self, other: Self) -> bool {
            core::ptr::eq(self.descriptor, other.descriptor)
                && core::ptr::eq(self.nodes, other.nodes)
                && self.index == other.index
        }
        pub fn descriptor(self) -> DocDescView<'v, 'a> {
            DocDescView {
                owner: self.descriptor,
                index: self.node().descriptor,
            }
        }
        pub fn state(self) -> DocState<'v, 'a> {
            match &self.node().kind {
                NodeKind::Null => DocState::Null,
                NodeKind::Scalar(v) => DocState::Scalar(v),
                NodeKind::Object(_) => DocState::Object,
                NodeKind::Seq(_) => DocState::Seq,
            }
        }
        pub fn member(
            self,
            name: &CheckedText<'_>,
            g: &mut RequestGrant<'_>,
        ) -> Result<Presence<Self>> {
            g.consume_work(1)?;
            let declared = self
                .descriptor()
                .member_decl(name, g)?
                .ok_or_else(invalid)?;
            let NodeKind::Object(members) = &self.node().kind else {
                return Err(invalid());
            };
            match crate::map::doc_find(members.as_slice(), name, |v| &v.name, g)? {
                Ok(i) => Ok(Presence::Present(Self {
                    index: members.as_slice()[i].child,
                    ..self
                })),
                Err(_) if declared.optional => Ok(Presence::Missing),
                Err(_) => Err(invalid()),
            }
        }
        pub fn seq_len(self, g: &mut RequestGrant<'_>) -> Result<u64> {
            g.consume_work(1)?;
            let NodeKind::Seq(children) = &self.node().kind else {
                return Err(invalid());
            };
            crate::units(children.as_slice().len())
        }
        pub fn seq_index(
            self,
            index: &BigInt<'_>,
            g: &mut RequestGrant<'_>,
        ) -> Result<Presence<Self>> {
            g.consume_work(1)?;
            let NodeKind::Seq(children) = &self.node().kind else {
                return Err(invalid());
            };
            match crate::array::doc_index(index, children.as_slice().len(), g)? {
                Some(i) => Ok(Presence::Present(Self {
                    index: children.as_slice()[i],
                    ..self
                })),
                None => Ok(Presence::Missing),
            }
        }
    }
}
