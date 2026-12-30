// Only the initiative venture supplies this dungeon as a starting choice.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Dungeon,
    deck_limit: None,
    extras: &CardExtras {
        dungeon_rooms: &[
            DungeonRoom {
                name: "Secret Entrance",
                exits: &[1, 2],
            },
            DungeonRoom {
                name: "Forge",
                exits: &[3, 4],
            },
            DungeonRoom {
                name: "Lost Well",
                exits: &[4, 5],
            },
            DungeonRoom {
                name: "Trap!",
                exits: &[6],
            },
            DungeonRoom {
                name: "Arena",
                exits: &[6, 7],
            },
            DungeonRoom {
                name: "Stash",
                exits: &[7],
            },
            DungeonRoom {
                name: "Archives",
                exits: &[8],
            },
            DungeonRoom {
                name: "Catacombs",
                exits: &[8],
            },
            DungeonRoom {
                name: "Throne of the Dead Three",
                exits: &[],
            },
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[
        // Secret Entrance
        TriggeredAbility::untargeted(
            TriggerCondition::DungeonRoom,
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                1,
            ))],
        ),
        // Forge
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                2,
            )],
        },
        // Lost Well
        TriggeredAbility::untargeted(TriggerCondition::DungeonRoom, &[Instruction::scry(2)]),
        // Trap!
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(5),
            )],
        },
        // Arena
        TriggeredAbility {
            condition: TriggerCondition::DungeonRoom,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::GoadTargets],
        },
        // Stash
        TriggeredAbility::untargeted(
            TriggerCondition::DungeonRoom,
            &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        ),
        // Archives
        TriggeredAbility::untargeted(TriggerCondition::DungeonRoom, &[Instruction::draw(1)]),
        // Catacombs
        TriggeredAbility::untargeted(
            TriggerCondition::DungeonRoom,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(18177),
                1,
            )],
        ),
        // Throne of the Dead Three
        TriggeredAbility::untargeted(
            TriggerCondition::DungeonRoom,
            &[
                Instruction::CaptureEntryResult,
                Instruction::SelectLibrary(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                        optional: false,
                        reveal: true,
                        remainder: LibraryRemainder::Shuffle,
                    },
                    look: LibraryLook::Fixed(10),
                    destination: LibraryPickDestination::BattlefieldWithCounters(&[(
                        CounterKind::PlusOne,
                        3,
                    )]),
                    public: true,
                    maximum_mana_value: None,
                }),
                Instruction::GrantEntryResultKeywordsUntilNextTurn(Keywords::HEXPROOF),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
