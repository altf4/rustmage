pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 3),
    keywords: Keywords::HASTE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledMulticoloredCreatureKeywords(Keywords::HASTE),
        ],
    }],
    ..CardRules::EMPTY
};
