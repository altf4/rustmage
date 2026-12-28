pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PreventPlayerDamageThisTurn,
            Instruction::PreventControlledCreatureDamageThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
