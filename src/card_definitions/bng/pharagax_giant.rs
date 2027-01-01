pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        tribute: Some(2),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersTributeUnpaid,
        &[Instruction::damage_players(PlayerSet::Opponent, 5)],
    )],
    ..CardRules::EMPTY
};
