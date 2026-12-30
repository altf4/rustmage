pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::attachment_stats(3, 0),
            StaticAbilityFragment::AttachedAllCreatureTypes,
        ],
    }],

    ..CardRules::EMPTY
};
