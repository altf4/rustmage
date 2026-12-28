pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDoorUnlocked(RoomDoor::Left),
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileTopPlay {
                amount: 2,
                next_turn: true,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AttackDeclared {
                minimum: 1,
                power_min: None,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_creatures(
                CreatureSet::Matching(&[CreatureFilter {
                    attacking: true,
                    ..CreatureFilter::YOURS
                }]),
                1,
                0,
            )],
        },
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
