pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(6),
            destination: LibraryPickDestination::BattlefieldTapped,
            public: false,
            maximum_mana_value: None,
        },
    )])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Blue, ChoiceColor::Green],
            ))
        },
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[
            Instruction::exile_counted(CREATURE_KIND),
            Instruction::if_any_counted(1),
            Instruction::create_tokens(Card(5246), 1),
        ],
    )],
    ..CardRules::EMPTY
};
