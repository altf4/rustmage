pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
            "Mu Yanling, Celestial Wind",
        )),
    ])],
    ..CardRules::EMPTY
};
