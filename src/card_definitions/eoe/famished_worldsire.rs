// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    triggers: &[
        TriggeredAbility::ward::<3>(),
        TriggeredAbility::enters(&[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::All,
                filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::Shuffle,
            },
            look: LibraryLook::Amount(AmountValue::SourcePower),
            destination: LibraryPickDestination::BattlefieldTapped,
            public: false,
            maximum_mana_value: None,
        })]),
    ],
    extras: &CardExtras {
        devour: Some(DevourSpec {
            kinds: LAND_KIND,
            counters_per_permanent: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
