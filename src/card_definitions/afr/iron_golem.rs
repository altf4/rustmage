pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::AttacksEachCombat,
            StaticAbilityFragment::BlocksEachCombat,
        ],
    }],
    ..CardRules::EMPTY
};
