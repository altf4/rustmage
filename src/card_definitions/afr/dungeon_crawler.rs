pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::DungeonCompleted,
        },
        &[
            Instruction::may(1),
            Instruction::ReturnSourceToHand(TargetZone::Graveyard),
        ],
    )],
    entry: EntryTapped::Always,

    ..CardRules::EMPTY
};
