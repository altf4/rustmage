pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(2),
        },
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO,
        &[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: PlayerCounterKind::Energy,
                amount: 2,
            }),
            Instruction::ExileBattlefieldSourceReturn {
                transformed: false,
                under_owner: true,
            },
        ],
    )],
    ..CardRules::EMPTY
};
