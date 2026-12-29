// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(u16::MAX),
                filter: LibrarySelectionFilter::Kinds(PERMANENT_KINDS & !BATTLE_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::Graveyard,
            },
            look: LibraryLook::ChosenX,
            destination: LibraryPickDestination::Battlefield,
            public: true,
            maximum_mana_value: Some(AmountValue::ChosenX),
        })],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
