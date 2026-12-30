pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachedAllCreatureTypes,
        ],
    }],

    ..CardRules::EMPTY
};
