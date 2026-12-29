pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: object(16 | 32),
            min: 1,
            max: 2,
        }),
        &[Instruction::DESTROY],
    ),
    ..CardRules::EMPTY
};
