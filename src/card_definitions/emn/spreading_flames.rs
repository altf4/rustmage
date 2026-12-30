pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(6, TargetRule::CREATURE),
        &[Instruction::DamageDivided {
            total: AmountValue::Fixed(6),
            remember_creatures: false,
        }],
    ),
    ..CardRules::EMPTY
};
