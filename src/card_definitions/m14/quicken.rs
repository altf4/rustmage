pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantNextSorceryFlashThisTurn,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
