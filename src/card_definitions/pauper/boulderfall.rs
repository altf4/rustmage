pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Any,
            min: 0,
            max: usize::MAX,
        }),
        &[Instruction::DamageDivided { total: 5 }],
    ),
    ..CardRules::EMPTY
};
