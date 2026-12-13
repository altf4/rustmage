pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Dungeon,
    deck_limit: None,
    extras: &CardExtras {
        dungeon_rooms: &[
            DungeonRoom {
                name: "Cave Entrance",
                exits: &[1, 2],
            },
            DungeonRoom {
                name: "Goblin Lair",
                exits: &[3, 4],
            },
            DungeonRoom {
                name: "Mine Tunnels",
                exits: &[4, 5],
            },
            DungeonRoom {
                name: "Storeroom",
                exits: &[6],
            },
            DungeonRoom {
                name: "Dark Pool",
                exits: &[6],
            },
            DungeonRoom {
                name: "Fungi Cavern",
                exits: &[6],
            },
            DungeonRoom {
                name: "Temple of Dumathoin",
                exits: &[],
            },
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[
        // Cave Entrance
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(1)],
        },
        // Goblin Lair
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5324),
                amount: 1,
                tapped: false,
            }],
        },
        // Mine Tunnels
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5302),
                amount: 1,
                tapped: false,
            }],
        },
        // Storeroom
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: one(TargetRule::Creature),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
        // Dark Pool
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::Opponent, 1),
                Instruction::GainLife(PlayerSet::Controller, 1),
            ],
        },
        // Fungi Cavern
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: one(TargetRule::Creature),
            program: &[Instruction::TargetStatsUntilNextTurn {
                power: -4,
                toughness: 0,
            }],
        },
        // Temple of Dumathoin
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};
