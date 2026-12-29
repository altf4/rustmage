pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Attacking,
                },
                predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
            }),
            program: &[Instruction::grow(Subject::Targets, -1, -2)],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
    ],
    ..CardRules::EMPTY
};
