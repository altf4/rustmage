pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
            "Ajani, Inspiring Leader",
        )),
    ])],
    ..CardRules::EMPTY
};
