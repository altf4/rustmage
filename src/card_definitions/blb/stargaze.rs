pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Amount(AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                }),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::ChosenX,
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::Graveyard,
                },
            )),
            Instruction::LoseLifeScaled(PlayerSet::Controller, AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
