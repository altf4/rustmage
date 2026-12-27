pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Destroy,
            Instruction::LoseLifeTargetController(2),
        ],
    ),
    ..CardRules::EMPTY
};
