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
            program: &[Instruction::scry(1)],
        },
        // Goblin Lair
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5324), 1)],
        },
        // Mine Tunnels
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        },
        // Storeroom
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        // Dark Pool
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
            ],
        },
        // Fungi Cavern
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::TargetStatsUntilNextTurn {
                power: -4,
                toughness: 0,
            }],
        },
        // Temple of Dumathoin
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
