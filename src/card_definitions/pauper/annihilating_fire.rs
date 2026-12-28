pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::damage(3),
            Instruction::ExileDamagedCreatureIfDiesThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
