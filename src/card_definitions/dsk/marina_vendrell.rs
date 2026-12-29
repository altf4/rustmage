// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::All,
                filter: LibrarySelectionFilter::Kinds(ENCHANTMENT_KIND),
                optional: false,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(7),
            destination: LibraryPickDestination::Hand,
            public: true,
            maximum_mana_value: None,
        },
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Room"),
            }),
            &[Instruction::ChooseRoomDoor {
                selection: crate::engine::RoomSelection::Target,
                operation: crate::engine::RoomOperation::Either,
            }],
        )
    }],
    ..CardRules::EMPTY
};
