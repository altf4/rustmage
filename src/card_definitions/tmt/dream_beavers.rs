pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
        Instruction::gain_life(1),
        Instruction::scry(1),
    ])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
