pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 1,
            max: 2,
        }),
        &[Instruction::PreventDamageFromTargetsThisTurn { combat_only: false }],
    ),
    ..CardRules::EMPTY
};
