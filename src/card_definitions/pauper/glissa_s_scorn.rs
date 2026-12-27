pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(16)),
        &[
            Instruction::Destroy,
            Instruction::LoseLifeTargetController(1),
        ],
    ),
    ..CardRules::EMPTY
};
