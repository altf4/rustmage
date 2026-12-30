pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CantAttackAlone,
            StaticAbilityFragment::CantBlockAlone,
        ],
    }],
    ..CardRules::EMPTY
};
