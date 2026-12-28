pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Any,
            min: 0,
            max: usize::MAX,
        }),
        &[Instruction::DamageDivided {
            total: AmountValue::Fixed(4),
            remember_creatures: false,
        }],
    ),
    ..CardRules::EMPTY
};
