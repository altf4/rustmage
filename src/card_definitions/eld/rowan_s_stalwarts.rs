pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
            "Rowan, Fearless Sparkmage",
        )),
    ])],
    ..CardRules::EMPTY
};
