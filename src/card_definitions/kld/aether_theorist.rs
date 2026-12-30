pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(3),
        },
    ])],
    activated: &[ActivatedAbility::tap(&[
        Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
            kind: PlayerCounterKind::Energy,
            amount: 1,
        }),
        Instruction::scry(1),
    ])],
    ..CardRules::EMPTY
};
