pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT),
        &[
            Instruction::DESTROY,
            Instruction::LoseLifeTargetController(1),
        ],
    ),
    ..CardRules::EMPTY
};
