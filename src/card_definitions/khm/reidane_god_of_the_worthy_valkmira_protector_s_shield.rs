pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentSnowLandsEnterTapped],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::OpponentNoncreatureSpellTaxAtManaValue {
                    minimum: 4,
                    generic: 2,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
