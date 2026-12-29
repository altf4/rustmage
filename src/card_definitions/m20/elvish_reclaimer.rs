pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::Count(CountFilter::in_your_graveyard(LAND_KIND)),
                    minimum: 3,
                },
                2,
                2,
            ),
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Land,
            1,
            true,
        ))],
    )],
    ..CardRules::EMPTY
};
