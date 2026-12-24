//! Exact synthetic durable ACK, monotone verified match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProbeKey {
    pub group: [u8; 16],
    pub leader: u64,
    pub config: u64,
    pub term: u64,
    pub peer: u64,
    pub nonce: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Probe {
    pub key: ProbeKey,
    pub previous: u64,
    pub highest_sent: u64,
    pub verified_match: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ack {
    pub key: ProbeKey,
    pub index: u64,
    pub positive: bool,
    pub durable_marker: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AckStatus {
    Ignored,
    Invalid,
    Unproved,
    Negative,
    Observed,
}
pub fn observe_ack(old: Probe, ack: Ack) -> (Probe, AckStatus) {
    if old.previous > old.highest_sent || old.verified_match > old.highest_sent {
        return (old, AckStatus::Invalid);
    }
    if old.key != ack.key {
        return (old, AckStatus::Ignored);
    }
    if !ack.positive {
        return (old, AckStatus::Negative);
    }
    if ack.index < old.previous || ack.index > old.highest_sent {
        return (old, AckStatus::Invalid);
    }
    if !ack.durable_marker {
        return (old, AckStatus::Unproved);
    }
    (
        Probe {
            verified_match: old.verified_match.max(ack.index),
            ..old
        },
        AckStatus::Observed,
    )
}
