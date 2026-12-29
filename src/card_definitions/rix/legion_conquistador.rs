pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Name("Legion Conquistador"),
            u64::MAX,
        )),
    ])],
    ..CardRules::EMPTY
};
