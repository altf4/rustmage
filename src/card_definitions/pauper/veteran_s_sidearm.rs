const BONUS: Stats = Stats {
    power: 1,
    toughness: 1,
};
const ATTACHED: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(1))],
    static_groups: ATTACHED,
    ..CardRules::EMPTY
};
