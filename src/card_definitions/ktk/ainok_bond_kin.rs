pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::outlast(ManaCost::with_symbols(
        1,
        &[ChoiceColor::White],
    ))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::CounterKeywords(
            CounterGrant::plus_one(Keywords::FIRST_STRIKE),
        )],
    }],
    ..CardRules::EMPTY
};
