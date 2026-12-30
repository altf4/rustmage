pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CantAttackAlone,
            StaticAbilityFragment::CantBlockAlone,
        ],
    }],
    ..CardRules::EMPTY
};
