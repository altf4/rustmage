pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    keywords: Keywords::FLASH,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Emerge(ManaCost::with_symbols(
                7,
                &[ChoiceColor::Blue],
            ))],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::HEXPROOF).when(StatValue::SourceEnteredThisTurn),
            )],
        },
    ],
    ..CardRules::EMPTY
};
