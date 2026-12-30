pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
    ])],
    ..CardRules::EMPTY
};
