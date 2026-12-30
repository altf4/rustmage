pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::NameOfOtherControlledCreature,
            1,
        )),
    ])],
    ..CardRules::EMPTY
};
