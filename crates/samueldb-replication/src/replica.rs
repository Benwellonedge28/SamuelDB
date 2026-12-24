//! Scoped term and vote fixture markers, not an election.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoteState {
    pub group: [u8; 16],
    pub config: u64,
    pub term: u64,
    pub voted: Option<[u8; 16]>,
    pub fenced: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoteRequest {
    pub group: [u8; 16],
    pub config: u64,
    pub term: u64,
    pub candidate: [u8; 16],
    pub log_eligible: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoteProof {
    pub request: VoteRequest,
    pub term_update: bool,
    pub vote_barrier: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoteStatus {
    Refused,
    Existing,
    Fenced,
    Candidate,
    Recorded,
}
pub fn vote(
    mut old: VoteState,
    request: VoteRequest,
    proof: Option<VoteProof>,
) -> (VoteState, VoteStatus) {
    if old.fenced {
        return (old, VoteStatus::Fenced);
    }
    if old.group != request.group || old.config != request.config || request.term < old.term {
        return (old, VoteStatus::Refused);
    }
    let exact = proof.filter(|p| p.request == request);
    if request.term > old.term {
        if !exact.is_some_and(|p| p.term_update) {
            old.fenced = true;
            return (old, VoteStatus::Fenced);
        }
        old.term = request.term;
        old.voted = None;
    }
    if !request.log_eligible {
        return (old, VoteStatus::Refused);
    }
    if let Some(v) = old.voted {
        return (
            old,
            if v == request.candidate {
                VoteStatus::Existing
            } else {
                VoteStatus::Refused
            },
        );
    }
    match exact {
        Some(p) if p.vote_barrier => {
            old.voted = Some(request.candidate);
            (old, VoteStatus::Recorded)
        }
        Some(_) => {
            old.fenced = true;
            (old, VoteStatus::Fenced)
        }
        None => (old, VoteStatus::Candidate),
    }
}
