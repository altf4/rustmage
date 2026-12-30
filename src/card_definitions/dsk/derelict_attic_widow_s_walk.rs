pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfDoorUnlocked(RoomDoor::Left),
            &[Instruction::draw(2), Instruction::lose_life(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledCreatureAttacksAlone,
            &[
                Instruction::grow(Subject::Entering, 1, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Entering,
                    keywords: Keywords::DEATHTOUCH,
                },
            ],
        ),
    ],
    extras: &CardExtras {
        room: Some(&RoomSpec {
            halves: [Card(5633), Card(5634)],
            triggers: &[(0, RoomDoor::Left), (1, RoomDoor::Right)],
            static_groups: &[],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
