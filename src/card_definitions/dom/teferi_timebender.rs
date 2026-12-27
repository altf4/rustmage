// Direct typed behavior from the paired Oracle and pinned XMage sources.
const PLUS: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(2),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::Single(TargetSpec {
        rule: object(1 | 16),
        min: 0,
        max: 1,
    }),
    program: &[Instruction::Untap],
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    sorcery: true,
    once_per_turn: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        PLUS,
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GainLife(PlayerSet::Controller, 2),
                Instruction::Draw(PlayerSet::Controller, 2),
            ],
            ..PLUS
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-9),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExtraTurn {
                power_up_prohibited: false,
            }],
            ..PLUS
        },
    ],
    ..CardRules::EMPTY
};
