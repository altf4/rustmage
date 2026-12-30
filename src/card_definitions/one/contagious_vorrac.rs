pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::SelectLibraryToHandRememberCount(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(LAND_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        )),
        Instruction::IfAmountAtLeast {
            value: AmountValue::MovedCount,
            minimum: 1,
            skip: 1,
        },
        Instruction::Skip(1),
        Instruction::Proliferate(AmountValue::Fixed(1)),
    ])],
    ..CardRules::EMPTY
};
