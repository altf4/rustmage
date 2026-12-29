const BONUS: Stats = Stats {
    power: 0,
    toughness: 2,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BONUS),
            StaticAbilityFragment::AttachmentToxic(1),
        ],
    }],
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
