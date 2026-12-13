pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Dungeon,
    deck_limit: None,
    extras: &CardExtras {
        dungeon_rooms: &[
            DungeonRoom {
                name: "Yawning Portal",
                exits: &[1],
            },
            DungeonRoom {
                name: "Dungeon Level",
                exits: &[2, 3],
            },
            DungeonRoom {
                name: "Goblin Bazaar",
                exits: &[4],
            },
            DungeonRoom {
                name: "Twisted Caverns",
                exits: &[4],
            },
            DungeonRoom {
                name: "Lost Level",
                exits: &[5, 6],
            },
            DungeonRoom {
                name: "Runestone Caverns",
                exits: &[7],
            },
            DungeonRoom {
                name: "Muiral's Graveyard",
                exits: &[7],
            },
            DungeonRoom {
                name: "Deep Mines",
                exits: &[8],
            },
            DungeonRoom {
                name: "Mad Wizard's Lair",
                exits: &[],
            },
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[
        // Yawning Portal
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        // Dungeon Level
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(1)],
        },
        // Goblin Bazaar
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5302),
                amount: 1,
                tapped: false,
            }],
        },
        // Twisted Caverns
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: one(TargetRule::Creature),
            program: &[Instruction::PreventTargetAttackUntilNextTurn],
        },
        // Lost Level
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(2)],
        },
        // Runestone Caverns
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(2),
                },
                Instruction::PlayRememberedExilePaid,
            ],
        },
        // Muiral's Graveyard
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(8684),
                amount: 2,
                tapped: false,
            }],
        },
        // Deep Mines
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(3)],
        },
        // Mad Wizard's Lair
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DrawRememberedObjects(3),
                Instruction::RevealRememberedHandMayCastOneFree,
            ],
        },
    ],
    ..CardRules::EMPTY
};
