//! Exact private CV1 scalar-field correspondence. No destination authority,
//! storage operation, encoding conversion or public envelope.
use crate::{admit, CodecRequest, Direction, G1vTypedDecoder, G1vTypedEncoder, ScopeStatus};
use samueldb_error::{G1vError, OperationPhase, Result};
use samueldb_platform::VolatileMemoryProvider;
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_types::{DeclaredType, FieldRole, LayoutIdentity, TypeDescriptor, TypeRole};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Comparator {
    ExactScalar,
    ExactKeyOrder,
}

pub struct FieldDeclaration<'v, 'p, 'a> {
    pub role: &'v FieldRole<'p, 'a>,
    pub descriptor: TypeDescriptor,
    pub optional: bool,
    pub comparator: Comparator,
    /// Canonical CV1 nonnegative integer frame; required for Decimal display
    /// scale. This is independent presentation metadata, not value precision.
    pub presentation_scale: Option<&'v [u8]>,
    pub original_ordinal: u64,
}
pub struct Inventory<'v, 'p, 'a> {
    pub layout: &'v LayoutIdentity<'p, 'a>,
    /// Caller supplies complete owner-admitted inventory in projection order.
    pub fields: &'v [FieldDeclaration<'v, 'p, 'a>],
}

#[derive(Clone, Copy)]
pub enum FramePresence<'v> {
    Absent,
    Present(&'v [u8]),
}
pub struct FieldInput<'v, 'p, 'a> {
    pub role: &'v FieldRole<'p, 'a>,
    pub presence: FramePresence<'v>,
}
pub struct MapRequest<'v, 'p, 'a> {
    pub source: Inventory<'v, 'p, 'a>,
    pub target: Inventory<'v, 'p, 'a>,
    pub input: &'v [FieldInput<'v, 'p, 'a>],
}

pub struct TransferField<'v, 'p, 'a> {
    declaration: &'v FieldDeclaration<'v, 'p, 'a>,
    frame: Option<ChargedBuffer<'a, Vec<u8>>>,
}
impl<'v, 'p, 'a> TransferField<'v, 'p, 'a> {
    pub fn declaration(&self) -> &'v FieldDeclaration<'v, 'p, 'a> {
        self.declaration
    }
    pub fn presence(&self) -> FramePresence<'_> {
        match &self.frame {
            None => FramePresence::Absent,
            Some(frame) => FramePresence::Present(frame.as_slice()),
        }
    }
    fn release_checked(self) -> Result<()> {
        self.frame.map_or(Ok(()), ChargedBuffer::release_checked)
    }
}

pub struct StagedMap<'v, 'p, 'a> {
    fields: ChargedBuffer<'a, Vec<TransferField<'v, 'p, 'a>>>,
}
impl<'v, 'p, 'a> StagedMap<'v, 'p, 'a> {
    pub fn fields(&self) -> &[TransferField<'v, 'p, 'a>] {
        self.fields.as_slice()
    }
    pub fn release_checked(mut self) -> Result<()> {
        let mut state = Ok(());
        while let Some(i) = self.fields.as_slice().len().checked_sub(1) {
            let field = self
                .fields
                .swap_remove_owned(i)
                .ok_or_else(crate::encoder::invalid)?;
            state = state.and(field.release_checked());
        }
        state.and(self.fields.release_checked())
    }
}
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| crate::encoder::overflow())
}
fn invalid() -> G1vError {
    crate::encoder::invalid()
}

fn exact_frame<'a>(
    descriptor: TypeDescriptor,
    input: &[u8],
    provider: &VolatileMemoryProvider<'_>,
    grant: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let decode = admit(
        ScopeStatus::Admitted,
        CodecRequest::G1vScalar,
        Direction::Decode,
    )?;
    let encode = admit(
        ScopeStatus::Admitted,
        CodecRequest::G1vScalar,
        Direction::Encode,
    )?;
    let value = G1vTypedDecoder::decode_scalar(&decode, descriptor, input, grant)?.into_value();
    let result = G1vTypedEncoder::encode_scalar(&encode, provider, descriptor, &value, grant);
    value.release_checked()?;
    let output = result?;
    let check = grant.consume_work(units(input.len())?).and_then(|()| {
        if output.as_slice() == input {
            Ok(())
        } else {
            Err(invalid())
        }
    });
    if let Err(e) = check {
        output.release_checked()?;
        return Err(e);
    }
    Ok(output)
}
fn check_inventory(
    inventory: &Inventory<'_, '_, '_>,
    source: bool,
    grant: &mut RequestGrant<'_>,
    checkpoint: &mut impl FnMut() -> Result<()>,
) -> Result<()> {
    for (i, field) in inventory.fields.iter().enumerate() {
        checkpoint()?;
        grant.consume_work(1)?;
        if !field.role.layout().same_layout(inventory.layout)
            || field.descriptor.context() != inventory.layout.context()
            || !matches!(field.descriptor.role(), TypeRole::Field { .. })
            || (source && field.original_ordinal != units(i)?)
            || field.original_ordinal >= units(inventory.fields.len())?
            || (field.comparator == Comparator::ExactKeyOrder
                && !field.descriptor.declared().supports_key())
            || (field.presentation_scale.is_some()
                != (field.descriptor.declared() == DeclaredType::Decimal))
        {
            return Err(invalid());
        }
        for other in &inventory.fields[..i] {
            checkpoint()?;
            grant.consume_work(1)?;
            if other.role.field_id() == field.role.field_id()
                || other.original_ordinal == field.original_ordinal
            {
                return Err(invalid());
            }
        }
    }
    Ok(())
}
fn same_semantics(
    source: &FieldDeclaration<'_, '_, '_>,
    target: &FieldDeclaration<'_, '_, '_>,
    grant: &mut RequestGrant<'_>,
) -> Result<()> {
    grant.consume_work(1)?;
    match (source.presentation_scale, target.presentation_scale) {
        (Some(s), Some(t)) => {
            grant.consume_work(units(s.len())?)?;
            grant.consume_work(units(t.len())?)?;
            if s != t {
                return Err(invalid());
            }
        }
        (None, None) => {}
        _ => return Err(invalid()),
    }
    if source.role.field_id() != target.role.field_id()
        || source.descriptor.declared() != target.descriptor.declared()
        || source.descriptor.role() != target.descriptor.role()
        || source.descriptor.context().version() != target.descriptor.context().version()
        || source.optional != target.optional
        || source.comparator != target.comparator
        || source.original_ordinal != target.original_ordinal
    {
        return Err(invalid());
    }
    Ok(())
}

/// The owner callback rechecks both original admitted inventory scopes and stop
/// evidence before any processing, per field and before complete handoff.
/// No result escapes on refusal. The callback is not a write permission.
pub fn stage_exact_map<'v, 'p, 'a>(
    request: MapRequest<'v, 'p, 'a>,
    provider: &VolatileMemoryProvider<'_>,
    grant: &mut RequestGrant<'a>,
    mut checkpoint: impl FnMut() -> Result<()>,
) -> Result<StagedMap<'v, 'p, 'a>> {
    checkpoint()?;
    grant.consume_work(1)?;
    let n = request.source.fields.len();
    if request.target.fields.len() != n || request.input.len() != n {
        return Err(invalid());
    }
    check_inventory(&request.source, true, grant, &mut checkpoint)?;
    check_inventory(&request.target, false, grant, &mut checkpoint)?;
    for (i, input) in request.input.iter().enumerate() {
        checkpoint()?;
        grant.consume_work(1)?;
        if !input.role.layout().same_layout(request.source.layout) {
            return Err(invalid());
        }
        for prior in &request.input[..i] {
            checkpoint()?;
            grant.consume_work(1)?;
            if prior.role.field_id() == input.role.field_id() {
                return Err(invalid());
            }
        }
    }
    for target in request.target.fields {
        checkpoint()?;
        grant.consume_work(1)?;
        let source = request
            .source
            .fields
            .get(usize::try_from(target.original_ordinal).map_err(|_| invalid())?)
            .ok_or_else(invalid)?;
        same_semantics(source, target, grant)?;
    }
    checkpoint()?;
    let mut stage = StagedMap {
        fields: grant.try_retained_vector(units(n)?)?,
    };
    let result = (|| {
        for target in request.target.fields {
            checkpoint()?;
            grant.consume_work(1)?;
            let source = request
                .source
                .fields
                .get(usize::try_from(target.original_ordinal).map_err(|_| invalid())?)
                .ok_or_else(invalid)?;
            if let Some(scale) = source.presentation_scale {
                let descriptor = TypeDescriptor::bind(
                    source.descriptor.context(),
                    DeclaredType::Integer,
                    TypeRole::Field { nullable: false },
                )?;
                let decode = admit(
                    ScopeStatus::Admitted,
                    CodecRequest::G1vScalar,
                    Direction::Decode,
                )?;
                let value =
                    G1vTypedDecoder::decode_scalar(&decode, descriptor, scale, grant)?.into_value();
                let nonnegative = matches!(&value,samueldb_types::Value::Integer(n) if n.sign()!=samueldb_numeric::Sign::Negative);
                value.release_checked()?;
                if !nonnegative {
                    return Err(invalid());
                }
                exact_frame(descriptor, scale, provider, grant)?.release_checked()?;
            }
            let mut found = None;
            for input in request.input {
                checkpoint()?;
                grant.consume_work(1)?;
                if input.role.field_id() == source.role.field_id() {
                    found = Some(input);
                    break;
                }
            }
            let input = found.ok_or_else(invalid)?;
            let frame = match input.presence {
                FramePresence::Absent if source.optional => None,
                FramePresence::Absent => return Err(invalid()),
                FramePresence::Present(bytes) => {
                    let frame = exact_frame(source.descriptor, bytes, provider, grant)?;
                    let target_result = checkpoint()
                        .and_then(|()| exact_frame(target.descriptor, bytes, provider, grant));
                    match target_result {
                        Ok(verified) => {
                            frame.release_checked()?;
                            Some(verified)
                        }
                        Err(e) => {
                            frame.release_checked()?;
                            return Err(e);
                        }
                    }
                }
            };
            if let Err(field) = stage.fields.try_push_owned(TransferField {
                declaration: target,
                frame,
            }) {
                field.release_checked()?;
                return Err(G1vError::budget_exceeded(OperationPhase::Admission));
            }
        }
        checkpoint()
    })();
    if let Err(e) = result {
        stage.release_checked()?;
        return Err(e);
    }
    Ok(stage)
}
