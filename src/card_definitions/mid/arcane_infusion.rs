pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(INSTANT_OR_SORCERY),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ))],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            3,
            &[ChoiceColor::Blue, ChoiceColor::Red],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
