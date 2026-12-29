pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White])),
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Name("Magitek Infantry"),
            1,
            true,
        ))],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter {
                        other: true,
                        ..CountFilter::controlled(ARTIFACT_KIND)
                    }),
                    minimum: 1,
                },
                1,
                0,
            ),
        )],
    }],
    ..CardRules::EMPTY
};
