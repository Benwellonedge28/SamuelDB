//! Independently selected local W1 reference fixtures. No wire session,
//! actual registered capability, credential, transport or dispatch.
#![forbid(unsafe_code)]

#[cfg(any(
    all(feature = "w1-inert-reference", feature = "w1-hsstep0-reference"),
    all(feature = "w1-hello-codec0-reference", feature = "w1-inert-reference"),
    all(
        feature = "w1-hello-codec0-reference",
        feature = "w1-hsstep0-reference"
    )
))]
compile_error!("Select the independent W1 fixture cells separately");

#[cfg(any(feature = "w1-inert-reference", feature = "w1-hello-codec0-reference"))]
mod error;
#[cfg(any(feature = "w1-inert-reference", feature = "w1-hello-codec0-reference"))]
mod framing;
#[cfg(feature = "w1-hsstep0-reference")]
mod handshake;
#[cfg(any(feature = "w1-inert-reference", feature = "w1-hello-codec0-reference"))]
mod message;
#[cfg(feature = "w1-inert-reference")]
mod negotiation;
#[cfg(feature = "w1-inert-reference")]
mod version;

#[cfg(feature = "w1-inert-reference")]
pub use framing::inspect_exact_frame;
#[cfg(feature = "w1-hsstep0-reference")]
pub use handshake::{
    step_fixture, Binding, Event, FixtureContext, FixtureState, Observation, Phase, VerifierMarker,
};
#[cfg(all(
    feature = "w1-hello-codec0-reference",
    not(feature = "w1-inert-reference")
))]
use message::{FrameKind, FrameView};
#[cfg(feature = "w1-inert-reference")]
pub use message::{FrameKind, FrameView};
#[cfg(feature = "w1-inert-reference")]
pub use negotiation::{choose_fixture_bundle, Bundle, FeatureKey, Offer, Selection};
#[cfg(feature = "w1-inert-reference")]
pub use version::Version;

#[cfg(feature = "w1-hello-codec0-reference")]
mod codec;
#[cfg(feature = "w1-hello-codec0-reference")]
pub use codec::*;
