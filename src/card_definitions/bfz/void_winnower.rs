pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(11, 9),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentSpellsMustHaveOddManaValue],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentBlockersMustHaveOddManaValue],
        },
    ],
    ..CardRules::EMPTY
};
