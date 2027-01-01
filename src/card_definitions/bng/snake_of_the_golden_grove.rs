pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        tribute: Some(3),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersTributeUnpaid,
        &[Instruction::gain_life(4)],
    )],
    ..CardRules::EMPTY
};
