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
        ActivationCost::ZERO.with_self_sacrifice(),
        &[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: ENERGY,
                amount: 2,
            }),
            Instruction::drain_life(3),
        ],
    )],
    ..CardRules::EMPTY
};
