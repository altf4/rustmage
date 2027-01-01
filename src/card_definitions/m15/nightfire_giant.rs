const MOUNTAIN: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter {
        subtype: Some("Mountain"),
        ..CountFilter::controlled(LAND_KIND)
    }),
    minimum: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(MOUNTAIN, 1, 1),
        )],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red])),
        one(TargetRule::Any),
        &[Instruction::damage(2)],
    )],
    ..CardRules::EMPTY
};
