//! Correspondence of actual owner offer and independently checked media tuple.
//! Not physical qualification, writable provider, or recovered instance.
use crate::ProfileRequest;
use samueldb_registry::{Offer, Role, StaticEdition};
use samueldb_storage_api::{DurableConfig, MediaReview, MediaTuple};
pub(crate) struct ProviderSet {
    offer: Offer,
    media: MediaTuple,
}
impl ProviderSet {
    pub(crate) fn bind(
        request: ProfileRequest,
        offer: Offer,
        config: &DurableConfig,
        review: &MediaReview,
    ) -> samueldb_error::Result<Self> {
        if offer.descriptor() != request.open.descriptor
            || offer.scope() != request.open.local_scope
            || offer.descriptor().role() != Role::LocalDurableEnginePort
            || offer.descriptor().edition() != StaticEdition::D1cId1
        {
            return Err(crate::denied());
        }
        let media = config.expected();
        if !media.valid()
            || review.tuple() != media
            || media.store != request.open.expected_store.bytes()
            || media.provider != offer.descriptor().provider_qualification()
            || media.generation != offer.generation()
        {
            return Err(crate::denied());
        }
        Ok(Self { offer, media })
    }
    pub(crate) fn same(&self, other: &Self) -> bool {
        self.offer == other.offer && self.media == other.media
    }
}
