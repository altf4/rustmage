// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AnyOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Gate")]),
            1,
        )),
    ])],
    ..CardRules::EMPTY
};
