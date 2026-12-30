pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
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
                amount: 2,
            }),
            Instruction::PreventChosenSourceDamageToControllerThisTurn,
        ],
    )],
    ..CardRules::EMPTY
};
