// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Any,
            min: 1,
            max: 2,
        }),
        &[Instruction::DamageDivided { total: 2 }],
    ),
    ..CardRules::EMPTY
};
