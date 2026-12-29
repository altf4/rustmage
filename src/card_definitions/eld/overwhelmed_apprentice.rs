pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Opponent, 2),
        Instruction::scry(2),
    ])],
    ..CardRules::EMPTY
};
