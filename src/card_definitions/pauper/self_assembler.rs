pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[
                SearchFilter::Creature,
                SearchFilter::Subtype("Assembly-Worker"),
            ]),
            1,
        )),
    ])],
    ..CardRules::EMPTY
};
