pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDoorUnlocked(RoomDoor::Left),
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    extras: &CardExtras {
        room: Some(&RoomSpec {
            halves: [Card::from_catalogue_id(5623), Card::from_catalogue_id(5624)],
            triggers: &[(0, RoomDoor::Left), (1, RoomDoor::Right)],
            static_groups: &[],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
