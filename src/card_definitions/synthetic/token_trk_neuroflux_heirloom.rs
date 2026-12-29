// Printed Star Trek token behavior; source pinned in the paired provenance record.
const BOOST: Stats = Stats {
    power: 1,
    toughness: 1,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::AttachmentStats(BOOST)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: GROUPS,
    deck_limit: None,
    ..CardRules::EMPTY
};
