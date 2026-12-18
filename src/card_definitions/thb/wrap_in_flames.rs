pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 3,
        }),
        &[
            Instruction::Damage(1),
            Instruction::PreventTargetsBlockingThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
