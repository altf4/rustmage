pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 7,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::SearchLibraryGraveyardOrOutsideToHand(SearchFilter::Kinds(INSTANT_OR_SORCERY)),
    ])],
    ..CardRules::EMPTY
};
