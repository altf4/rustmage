pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(4),
        },
    ])],
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[
                Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                    kind: PlayerCounterKind::Energy,
                    amount: 2,
                }),
                Instruction::damage(1),
            ],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            &[
                Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                    kind: PlayerCounterKind::Energy,
                    amount: 8,
                }),
                Instruction::damage(6),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
