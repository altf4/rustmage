const PERMANENTS: SacrificeFilter = SacrificeFilter {
    kinds: CREATURE_KIND | LAND_KIND | ARTIFACT_KIND,
    ..SacrificeFilter::ANY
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
            program: &[Instruction::LoseLife(
                PlayerSet::Each,
                AmountValue::Fixed(1),
            )],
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
                Instruction::discard(1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::SacrificeDistinctCardTypes(PERMANENTS.kinds),
                    amount: AmountValue::Fixed(3),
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
            program: &[Instruction::create_tokens(Card::from_catalogue_id(8683), 1)],
        },
    ],
    ..CardRules::EMPTY
};
