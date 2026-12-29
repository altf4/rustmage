const AWARD_ENERGY: &[Instruction] = &[Instruction::PutPlayerCountersScaled {
    players: PlayerSet::Controller,
    kind: PlayerCounterKind::Energy,
    amount: AmountValue::Fixed(2),
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(AWARD_ENERGY),
        TriggeredAbility::untargeted(TriggerCondition::YOUR_OTHER_ARTIFACT_ENTERS, AWARD_ENERGY),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::ZERO
        },
        &[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: PlayerCounterKind::Energy,
                amount: 8,
            }),
            Instruction::ExtraTurn {
                power_up_prohibited: false,
            },
        ],
    )],
    ..CardRules::EMPTY
};
