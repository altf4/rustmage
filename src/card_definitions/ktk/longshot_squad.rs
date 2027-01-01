pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::outlast(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Green],
    ))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::CounterKeywords(
            CounterGrant::plus_one(Keywords::REACH),
        )],
    }],
    ..CardRules::EMPTY
};
