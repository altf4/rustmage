pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Groups(&[
            TargetSpec {
                rule: TargetRule::graveyard(0, TargetRelation::Opponent),
                min: 2,
                max: 2,
            },
            TargetSpec::one(object(16 | 32)),
        ]),
        program: &[
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
        ],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
