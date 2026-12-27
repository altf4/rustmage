const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::GainLife(PlayerSet::Controller, 2),
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        ),
        loyalty(
            -1,
            one(TargetRule::Creature),
            &[
                Instruction::Tap,
                Instruction::PreventNextControllerUntap(Subject::Targets),
            ],
        ),
        loyalty(
            -9,
            one(TargetRule::Player {
                opponent_only: true,
            }),
            &[
                Instruction::TapPlayerPermanents(PlayerSet::Targeted),
                Instruction::SkipNextUntapStep(PlayerSet::Targeted),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
