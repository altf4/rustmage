pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::AddMana(ManaProduction::Choice {
                    mask: 12,
                    amount: 1,
                }),
                Instruction::damage_players(PlayerSet::Controller, 1),
            ],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
    ],
    ..CardRules::EMPTY
};
