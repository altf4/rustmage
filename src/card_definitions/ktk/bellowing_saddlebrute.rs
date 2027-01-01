pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::If {
            guard: StepGuard::DidNotAttackThisTurn,
            skip: 1,
        },
        Instruction::lose_life(4),
    ])],
    ..CardRules::EMPTY
};
