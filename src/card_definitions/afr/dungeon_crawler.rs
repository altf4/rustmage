pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::DungeonCompleted,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::ReturnSourceToHand(TargetZone::Graveyard),
        ],
    }],
    entry: EntryTapped::Always,

    ..CardRules::EMPTY
};
