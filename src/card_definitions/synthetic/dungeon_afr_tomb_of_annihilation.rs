const PERMANENTS: SacrificeFilter = SacrificeFilter {
    kinds: 1 | 2 | 16,
    keywords: Keywords::NONE,
    source_only: false,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Dungeon,
    deck_limit: None,
    extras: &CardExtras {
        dungeon_rooms: &[
            DungeonRoom {
                name: "Trapped Entry",
                exits: &[1, 2],
            },
            DungeonRoom {
                name: "Veils of Fear",
                exits: &[3],
            },
            DungeonRoom {
                name: "Oubliette",
                exits: &[4],
            },
            DungeonRoom {
                name: "Sandfall Cell",
                exits: &[4],
            },
            DungeonRoom {
                name: "Cradle of the Death God",
                exits: &[],
            },
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[
        // Trapped Entry
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(PlayerSet::Each, 1)],
        },
        // Veils of Fear
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::MayDiscardOrLoseLife {
                players: PlayerSet::Each,
                amount: 2,
            }],
        },
        // Oubliette
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Discard(PlayerSet::Controller, 1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::SacrificeDistinctCardTypes(PERMANENTS.kinds as u16),
                    amount: 3,
                    players: PlayerSet::Controller,
                    filter: PERMANENTS,
                    optional_skip: None,
                },
            ],
        },
        // Sandfall Cell
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::MaySacrificeOrLoseLife {
                players: PlayerSet::Each,
                filter: PERMANENTS,
                life: 2,
            }],
        },
        // Cradle of the Death God
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(8683),
                amount: 1,
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
