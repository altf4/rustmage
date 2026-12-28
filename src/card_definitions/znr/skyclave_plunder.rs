pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Amount(AmountValue::Sum(&[
                AmountValue::Fixed(3),
                AmountValue::Stat(StatValue::PartySize),
            ])),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(3),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
        ))],
    ),
    ..CardRules::EMPTY
};
