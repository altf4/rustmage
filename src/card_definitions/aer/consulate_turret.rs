const TAP: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::Fixed(1),
            }],
            ..TAP
        },
        ActivatedAbility {
            targets: one(TargetRule::Union(&[
                TargetRule::PLAYER,
                object(PLANESWALKER_KIND),
            ])),
            program: &[
                Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                    kind: PlayerCounterKind::Energy,
                    amount: 3,
                }),
                Instruction::damage(2),
            ],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
