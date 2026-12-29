pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
        Instruction::gain_life(2),
    ])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
