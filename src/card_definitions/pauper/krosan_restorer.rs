pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(object(2)),
            program: &[Instruction::Untap(Subject::Targets)],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::GraveyardCardsAtLeast {
                kind: 0,
                minimum: 7,
            },
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::up_to(3, object(2)),
            program: &[Instruction::Untap(Subject::Targets)],
            once_per_turn: false,
            sorcery: false,
            cycling: false,
            exhaust: false,
        },
    ],
    ..CardRules::EMPTY
};
