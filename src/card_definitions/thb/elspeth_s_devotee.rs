pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
            "Elspeth, Undaunted Hero",
        )),
    ])],
    ..CardRules::EMPTY
};
