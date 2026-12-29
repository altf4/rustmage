pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::create_tapped_tokens(Card(6972), 1),
    ])],
    ..CardRules::EMPTY
};
