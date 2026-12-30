pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(1, 2, TargetRule::CREATURE),
        &[Instruction::PreventDamageFromTargetsThisTurn { combat_only: false }],
    ),
    ..CardRules::EMPTY
};
