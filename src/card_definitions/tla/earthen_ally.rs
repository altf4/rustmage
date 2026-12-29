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
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        exhaust: false,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 2,
            colored: [1, 1, 1, 1, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::your_permanent(LAND_KIND)),
        program: &[
            Instruction::AnimateEarthbendTargets,
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 5),
            Instruction::RegisterEarthbendReturn,
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
