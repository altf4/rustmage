pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 4,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::scry(3),
        Instruction::RevealTopDrawIf(LibrarySelectionFilter::AnyOf(&[
            LibrarySelectionFilter::Kinds(LAND_KIND),
            LibrarySelectionFilter::DoubleFaced,
        ])),
    ])],
    ..CardRules::EMPTY
};
