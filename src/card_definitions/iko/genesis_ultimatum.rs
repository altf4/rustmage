pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::All,
                    filter: LibrarySelectionFilter::Permanent,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::HandWithBattlefieldEntries,
                },
                look: LibraryLook::Fixed(5),
                destination: LibraryPickDestination::Battlefield,
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
