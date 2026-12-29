// Direct typed rules from the pinned Oracle and XMage sources.
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::FirstLifeLostThisTurn,
        &[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: ENERGY,
            amount: AmountValue::Fixed(1),
        }],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: ENERGY,
                amount: 2,
            }),
            Instruction::DrainLifeScaled(AmountValue::Fixed(3)),
        ],
    )],
    ..CardRules::EMPTY
};
