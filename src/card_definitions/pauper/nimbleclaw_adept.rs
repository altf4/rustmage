pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::ANY
            }),
            min: 2,
            max: 2,
        }),
        program: &[Instruction::Untap(Subject::Targets)],
        once_per_turn: true,
        sorcery: true,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
