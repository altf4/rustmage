pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocks,
        &[Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(1),
        }],
    )],
    activated: &[ActivatedAbility::tap(&[
        Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
            kind: PlayerCounterKind::Energy,
            amount: 3,
        }),
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};
