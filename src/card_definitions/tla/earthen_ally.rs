const ALLY_COLORS: ScalingModifier = ScalingModifier::source(
    StatValue::Colors(CountFilter {
        subtype: Some("Ally"),
        ..CountFilter::controlled(0)
    }),
    1,
    0,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(ALLY_COLORS)],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &ChoiceColor::ALL)),
        one(TargetRule::your_permanent(LAND_KIND)),
        &[
            Instruction::AnimateEarthbendTargets,
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 5),
            Instruction::RegisterEarthbendReturn,
        ],
    )],
    ..CardRules::EMPTY
};
