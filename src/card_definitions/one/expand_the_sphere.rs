pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibraryToRememberEntryCount {
                effect: LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(2),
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
                kinds: LAND_KIND,
            },
            Instruction::Proliferate(AmountValue::MovedCountShortfall(2)),
        ],
    ),
    ..CardRules::EMPTY
};
