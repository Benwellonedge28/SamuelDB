//! Immutable bulk-built Text tree with complete duplicate run traversal.
#![forbid(unsafe_code)]
#[cfg(feature = "ix-btree-f1")]
mod selected {
    use core::sync::atomic::AtomicBool;
    use samueldb_encoding::{AdmittedCodec, BoundG1vEncoder};
    use samueldb_error::Result;
    use samueldb_index_api::*;
    use samueldb_resource::{ChargedBuffer, RequestGrant};
    use samueldb_types::{compare_keys, DeclaredType, TypeDescriptor, TypeRole, Value};
    #[derive(Clone, Copy)]
    struct Node {
        first: usize,
        end: usize,
        children: Option<(usize, usize)>,
    }
    pub struct Stage<'b, 'a> {
        base: BoundFixture<'b, 'a, Value<'a>>,
        sorted: ChargedBuffer<'a, Vec<usize>>,
        nodes: ChargedBuffer<'a, Vec<Node>>,
        key: TypeDescriptor,
    }
    pub struct Codec<'h, 'r> {
        pub encoder: &'r BoundG1vEncoder<'h>,
        pub admission: &'r AdmittedCodec,
        pub key: TypeDescriptor,
    }
    pub fn build<'b, 'a>(
        expected: Descriptor,
        actual: Descriptor,
        ids: &[RowId],
        rows: &'b [FixtureRow<Value<'a>>],
        configuration: (usize, Codec<'_, '_>),
        g: &mut RequestGrant<'a>,
        stop: &AtomicBool,
    ) -> Result<Stage<'b, 'a>> {
        let (page_slots, codec) = configuration;
        if expected.domain != Domain::BtreeText {
            return Err(unsupported());
        }
        if page_slots < 2
            || codec.key.declared() != DeclaredType::Text
            || codec.key.role() != TypeRole::Key
        {
            return Err(invalid());
        }
        let base = admit_fixture(expected, actual, ids, rows, g, stop)?;
        let build = (|| {
            let mut sorted = g.try_retained_vector::<usize>(units(rows.len())?)?;
            let result = (|| {
                for &i in base.ordered_indices() {
                    step(g, stop, 1)?;
                    text(&rows[i].value, g, stop)?;
                    codec
                        .encoder
                        .encode_scalar(codec.admission, codec.key, &rows[i].value, g)?
                        .release_checked()?;
                    sorted.try_push(i)?;
                    let mut j = sorted.as_slice().len() - 1;
                    while j > 0 {
                        step(g, stop, 1)?;
                        let a = sorted.as_slice()[j - 1];
                        let b = sorted.as_slice()[j];
                        let order = compare_keys(codec.key, &rows[a].value, &rows[b].value, g)?;
                        if order.then(rows[a].id.cmp(&rows[b].id)).is_le() {
                            break;
                        }
                        sorted.as_mut_slice().swap(j - 1, j);
                        j -= 1;
                    }
                }
                Ok(())
            })();
            if let Err(e) = result {
                sorted.release_checked()?;
                return Err(e);
            }
            let tree = (|| {
                let capacity = rows
                    .len()
                    .checked_mul(2)
                    .and_then(|v| v.checked_add(1))
                    .ok_or_else(exhausted)?;
                let mut nodes = g.try_retained_vector::<Node>(units(capacity)?)?;
                let checked = (|| {
                    let mut at = 0;
                    if rows.is_empty() {
                        nodes.try_push(Node {
                            first: 0,
                            end: 0,
                            children: None,
                        })?
                    }
                    while at < rows.len() {
                        step(g, stop, 1)?;
                        let end = at
                            .checked_add(page_slots.min(rows.len() - at))
                            .ok_or_else(exhausted)?;
                        nodes.try_push(Node {
                            first: at,
                            end,
                            children: None,
                        })?;
                        at = end;
                    }
                    let mut start = 0;
                    let mut end = nodes.as_slice().len();
                    while end - start > 1 {
                        let mut i = start;
                        while i < end {
                            step(g, stop, 1)?;
                            let j = i
                                .checked_add(page_slots.min(end - i))
                                .ok_or_else(exhausted)?;
                            let first = nodes.as_slice()[i].first;
                            let last = nodes.as_slice()[j - 1].end;
                            nodes.try_push(Node {
                                first,
                                end: last,
                                children: Some((i, j)),
                            })?;
                            i = j;
                        }
                        start = end;
                        end = nodes.as_slice().len();
                    }
                    let root = nodes.as_slice().last().ok_or_else(invalid)?;
                    if root.first != 0 || root.end != rows.len() {
                        return Err(invalid());
                    }
                    base.current(actual, g, stop)
                })();
                if let Err(e) = checked {
                    nodes.release_checked()?;
                    return Err(e);
                }
                Ok(nodes)
            })();
            match tree {
                Ok(nodes) => Ok((sorted, nodes)),
                Err(e) => {
                    sorted.release_checked()?;
                    Err(e)
                }
            }
        })();
        match build {
            Ok((sorted, nodes)) => Ok(Stage {
                base,
                sorted,
                nodes,
                key: codec.key,
            }),
            Err(e) => {
                base.release_checked()?;
                Err(e)
            }
        }
    }
    pub enum Predicate<'b, 'a> {
        Equal(&'b Value<'a>),
        Range {
            lo: &'b Value<'a>,
            hi: &'b Value<'a>,
        },
    }
    impl<'b, 'a> Stage<'b, 'a> {
        fn test(
            &self,
            p: &Predicate<'_, 'a>,
            min: &Value<'a>,
            max: &Value<'a>,
            g: &mut RequestGrant<'a>,
            stop: &AtomicBool,
        ) -> Result<bool> {
            step(g, stop, 1)?;
            match p {
                Predicate::Equal(q) => Ok(!compare_keys(self.key, min, q, g)?.is_gt()
                    && !compare_keys(self.key, max, q, g)?.is_lt()),
                Predicate::Range { lo, hi } => Ok(compare_keys(self.key, min, hi, g)?.is_lt()
                    && !compare_keys(self.key, max, lo, g)?.is_lt()),
            }
        }
        pub fn seek<'s>(
            &'s self,
            current: Descriptor,
            p: Predicate<'_, 'a>,
            g: &mut RequestGrant<'a>,
            stop: &AtomicBool,
        ) -> Result<Candidate<'s, 'a, RowId>> {
            self.base.current(current, g, stop)?;
            let empty = match &p {
                Predicate::Equal(q) => {
                    text(q, g, stop)?;
                    false
                }
                Predicate::Range { lo, hi } => {
                    text(lo, g, stop)?;
                    text(hi, g, stop)?;
                    let order = compare_keys(self.key, lo, hi, g)?;
                    if order.is_gt() {
                        return Err(invalid());
                    }
                    order.is_eq()
                }
            };
            let mut out = g.try_retained_vector(units(self.sorted.as_slice().len())?)?;
            let checked = (|| {
                let mut stack =
                    g.try_retained_vector::<usize>(units(self.nodes.as_slice().len())?)?;
                let scan = (|| {
                    if !empty {
                        stack.try_push(self.nodes.as_slice().len() - 1)?
                    }
                    while !stack.as_slice().is_empty() {
                        step(g, stop, 1)?;
                        let at = stack.as_slice().len() - 1;
                        let i = stack.swap_remove_owned(at).ok_or_else(invalid)?;
                        let n = self.nodes.as_slice()[i];
                        if n.first == n.end {
                            continue;
                        }
                        let min = &self.base.rows()[self.sorted.as_slice()[n.first]].value;
                        let max = &self.base.rows()[self.sorted.as_slice()[n.end - 1]].value;
                        if !self.test(&p, min, max, g, stop)? {
                            continue;
                        }
                        if let Some((a, b)) = n.children {
                            for child in (a..b).rev() {
                                step(g, stop, 1)?;
                                stack.try_push(child)?
                            }
                        } else {
                            for j in n.first..n.end {
                                step(g, stop, 1)?;
                                let row = &self.base.rows()[self.sorted.as_slice()[j]];
                                if self.test(&p, &row.value, &row.value, g, stop)? {
                                    out.try_push(row.id)?
                                }
                            }
                        }
                    }
                    Ok(())
                })();
                stack.release_checked()?;
                scan
            })();
            if let Err(e) = checked {
                out.release_checked()?;
                return Err(e);
            }
            self.base.finish_copy(current, out, g, stop)
        }
        pub fn release_checked(self) -> Result<()> {
            self.nodes
                .release_checked()
                .and(self.sorted.release_checked())
                .and(self.base.release_checked())
        }
    }
}
#[cfg(feature = "ix-btree-f1")]
pub use selected::*;

#[cfg(all(test, feature = "verify-online-index-fixture-cuts"))]
#[path = "../../../tests/fault/online_index_cutover.rs"]
mod online_index_cutover;
