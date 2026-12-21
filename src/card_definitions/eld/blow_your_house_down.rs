pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 3,
        }),
        &[
            Instruction::PreventTargetsBlockingThisTurn,
            Instruction::DestroyTargetsWithSubtype("Wall"),
        ],
    ),
    ..CardRules::EMPTY
};
