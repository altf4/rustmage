pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(3),
        },
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO,
        &[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: PlayerCounterKind::Energy,
                amount: 3,
            }),
            Instruction::GrowByOwnPower(Subject::Source),
        ],
    )],
    ..CardRules::EMPTY
};
