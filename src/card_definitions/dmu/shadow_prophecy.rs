pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Amount(AmountValue::Stat(StatValue::ControllerDomain)),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(2),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Graveyard,
                },
            )),
            Instruction::lose_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
