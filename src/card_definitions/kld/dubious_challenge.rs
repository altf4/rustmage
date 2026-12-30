pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::SelectLibraryToExileRemember(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(2),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Shuffle,
                },
                look: LibraryLook::Fixed(10),
                destination: LibraryPickDestination::Exile,
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::DeployRememberedExileUnderChooser,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            },
            Instruction::PutRememberedExiledPermanentsOntoBattlefield,
        ],
    ),
    ..CardRules::EMPTY
};
