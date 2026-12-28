pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibraryToHandRememberCount(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(5),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(5),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Graveyard,
                },
            )),
            Instruction::LoseLifeScaled(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::MovedCount,
                    factor: 3,
                },
            ),
        ],
    ),
    ..CardRules::EMPTY
};
