// Complete typed Oracle behavior; see paired source provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::SelectLibrary(
        LibrarySelectionEffect::to_hand(
            LibraryLook::Amount(AmountValue::Stat(StatValue::Count(
                CountFilter::controlled(CREATURE_KIND),
            ))),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::Graveyard,
            },
        ),
    )])],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            2,
            &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Black],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
