pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::create_tokens(Card(5310), 3),
        Instruction::mill(PlayerSet::Controller, 3),
    ])],
    ..CardRules::EMPTY
};
