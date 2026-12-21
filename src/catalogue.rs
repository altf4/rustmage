pub use rustmage_catalogue::CATALOGUE_VERSION;

// SAFETY: this assembly supplies the single immutable registry declared by
// rustmage-card-types, using the same exact-version catalogue type.
#[unsafe(export_name = "__rustmage_catalogue_v4_0_1_0")]
static LINKED_CATALOGUE: rustmage_core::cards::generated::Catalogue = rustmage_catalogue::CATALOGUE;
