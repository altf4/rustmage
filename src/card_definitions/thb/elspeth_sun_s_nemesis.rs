const fn loyalty(
    change: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            -1,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::creature_you_control(),
                min: 0,
                max: 2,
            }),
            &[Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 1,
            }],
        ),
        loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::CreateTokens {
                token: Card(5241),
                amount: 2,
                tapped: false,
            }],
        ),
        loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::GainLife(PlayerSet::Controller, 5)],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        escape_cost: Some((
            ManaCost {
                generic: 4,
                colored: [2, 0, 0, 0, 0, 0],
            },
            4,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
