pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfDoorUnlocked(RoomDoor::Left),
            &[Instruction::exile_and_play_through_next_turn(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YouAttack,
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_ATTACKERS,
                1,
                0,
            )],
        ),
    ],
    extras: &CardExtras {
        room: Some(&RoomSpec {
            halves: [Card(5651), Card(5652)],
            triggers: &[(0, RoomDoor::Left), (1, RoomDoor::Right)],
            static_groups: &[],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
