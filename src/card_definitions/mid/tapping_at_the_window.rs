pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(3),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::Graveyard,
            },
        ))],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
