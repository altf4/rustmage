pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage(1),
            Instruction::ExileDamagedIfDiesThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
