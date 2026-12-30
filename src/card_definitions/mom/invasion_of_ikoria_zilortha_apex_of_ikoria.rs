// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 6,
        x_symbols: 1,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::SearchLibraryAndOrGraveyardToBattlefieldUpToX(SearchFilter::AllOf(&[
            SearchFilter::Creature,
            SearchFilter::NonSubtype("Human"),
        ])),
    ])],
    ..CardRules::EMPTY
};
