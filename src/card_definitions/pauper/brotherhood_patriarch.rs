pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
        Instruction::gain_life(2),
    ])],
    ..CardRules::EMPTY
};
