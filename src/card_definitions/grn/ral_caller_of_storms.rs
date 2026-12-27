const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::Draw(PlayerSet::Controller, 1)],
        ),
        loyalty(
            -2,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Any,
                min: 1,
                max: 3,
            }),
            &[Instruction::DamageDivided { total: 3 }],
        ),
        loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::Draw(PlayerSet::Controller, 7),
                Instruction::DamagePlayerCreatures {
                    players: PlayerSet::Opponent,
                    amount: 7,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
