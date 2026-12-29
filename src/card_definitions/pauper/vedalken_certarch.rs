pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
            3,
        ),
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(object(CREATURE_KIND | LAND_KIND | ARTIFACT_KIND)),
        program: &[Instruction::Tap(Subject::Targets)],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
