const BOOST: Stats = Stats {
    power: 1,
    toughness: 1,
};
const EQUIPPED: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::AttachmentStats(BOOST)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: EQUIPPED,
    ..CardRules::EMPTY
};
