pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
        Instruction::gain_life(1),
    ])],
    ..CardRules::EMPTY
};
