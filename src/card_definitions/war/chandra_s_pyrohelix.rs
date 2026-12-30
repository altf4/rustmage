// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(1, 2, TargetRule::Any),
        &[Instruction::DamageDivided {
            total: AmountValue::Fixed(2),
            remember_creatures: false,
        }],
    ),
    ..CardRules::EMPTY
};
