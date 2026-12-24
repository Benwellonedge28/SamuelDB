//! Immutable synthetic extraction workflow proposal; no actual processor.
use crate::{invalid, n, step, unavailable, AtomicBool, RequestGrant, Result, SourceIdentity};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JobIdentity {
    pub job: [u8; 16],
    pub source: SourceIdentity,
    pub processor: [u8; 16],
    pub lease: u64,
    pub operation: [u8; 16],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JobState<'b> {
    Admitted,
    Working,
    Completed {
        result: [u8; 16],
        metadata: &'b [u8],
    },
    Unknown,
    Refused,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Job<'b> {
    identity: JobIdentity,
    original: JobIdentity,
    state: JobState<'b>,
}
pub struct ResultObservation<'b> {
    pub identity: JobIdentity,
    pub result: [u8; 16],
    pub metadata: &'b [u8],
    pub expected_extent: u64,
    pub independent_admission: bool,
    pub complete: bool,
}
pub fn admit_job(
    identity: JobIdentity,
    expected: JobIdentity,
    admitted: bool,
) -> Result<Job<'static>> {
    if !admitted || identity != expected {
        return Err(unavailable());
    }
    if identity.job == [0; 16]
        || identity.source.capture == [0; 16]
        || identity.source.generation == 0
        || identity.processor == [0; 16]
        || identity.lease == 0
        || identity.operation == [0; 16]
    {
        return Err(invalid());
    }
    Ok(Job {
        identity,
        original: identity,
        state: JobState::Admitted,
    })
}
impl<'b> Job<'b> {
    pub fn state(self) -> JobState<'b> {
        self.state
    }
    pub fn identity(self) -> JobIdentity {
        self.identity
    }
    pub fn working(self, expected: JobIdentity) -> Result<Self> {
        if self.identity != expected || self.state != JobState::Admitted {
            return Err(unavailable());
        }
        Ok(Self {
            state: JobState::Working,
            original: self.identity,
            ..self
        })
    }
    pub fn unknown(self, expected: JobIdentity) -> Result<Self> {
        if self.identity != expected || self.state != JobState::Working {
            return Err(unavailable());
        }
        Ok(Self {
            state: JobState::Unknown,
            ..self
        })
    }
    pub fn refused(self, expected: JobIdentity) -> Result<Self> {
        if self.identity != expected
            || !matches!(self.state, JobState::Admitted | JobState::Working)
        {
            return Err(unavailable());
        }
        Ok(Self {
            state: JobState::Refused,
            ..self
        })
    }
    pub fn propose_later_lease(
        self,
        prior: JobIdentity,
        next: JobIdentity,
        independent: bool,
    ) -> Result<Self> {
        if !independent
            || self.identity != prior
            || next.lease <= prior.lease
            || (JobIdentity {
                lease: prior.lease,
                ..next
            }) != prior
        {
            return Err(unavailable());
        }
        Ok(Self {
            identity: next,
            state: if self.state == JobState::Working {
                JobState::Unknown
            } else {
                self.state
            },
            ..self
        })
    }
    pub fn complete<'x>(
        self,
        observation: ResultObservation<'x>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<Job<'x>> {
        if observation.identity != self.identity || self.identity != self.original {
            return Err(unavailable());
        }
        self.resolve_observation(observation, g, c, false)
    }
    /// Successor may reconcile independently admitted exact original result;
    /// it cannot dispatch or pretend a stale different result belongs to its lease.
    pub fn reconcile_original<'x>(
        self,
        expected_current: JobIdentity,
        observation: ResultObservation<'x>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<Job<'x>> {
        if self.identity != expected_current
            || observation.identity != self.original
            || !matches!(self.state, JobState::Unknown | JobState::Completed { .. })
        {
            return Err(unavailable());
        }
        self.resolve_observation(observation, g, c, true)
    }
    fn resolve_observation<'x>(
        self,
        observation: ResultObservation<'x>,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
        reconcile: bool,
    ) -> Result<Job<'x>> {
        step(g, c, 1)?;
        if !observation.independent_admission
            || !observation.complete
            || observation.identity != self.original
            || observation.result == [0; 16]
            || n(observation.metadata.len())? != observation.expected_extent
        {
            return Err(unavailable());
        }
        match self.state {
            JobState::Working if !reconcile => {}
            JobState::Unknown if reconcile => {}
            JobState::Completed { result, metadata } => {
                step(
                    g,
                    c,
                    n(metadata.len())?
                        .checked_add(observation.expected_extent)
                        .ok_or_else(invalid)?,
                )?;
                if result != observation.result || metadata != observation.metadata {
                    return Err(unavailable());
                }
            }
            _ => return Err(unavailable()),
        }
        g.check_input_bytes(observation.expected_extent)?;
        step(g, c, observation.expected_extent)?;
        Ok(Job {
            identity: self.identity,
            original: self.original,
            state: JobState::Completed {
                result: observation.result,
                metadata: observation.metadata,
            },
        })
    }
}
