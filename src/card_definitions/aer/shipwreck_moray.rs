pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(4),
        },
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO,
        &[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: PlayerCounterKind::Energy,
                amount: 1,
            }),
            Instruction::grow(Subject::Source, 2, -2),
        ],
    )],
    ..CardRules::EMPTY
};
