const SLOT: TargetSpec = TargetSpec::one(TargetRule::Grouped {
    base: &TargetRule::Any,
    constraint: TargetGroupConstraint::DistinctOccurrences,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[SLOT; 3]),
        &[Instruction::DamageByGroupAmounts {
            amounts: &[1, 2, 3],
            exile_if_dies: None,
        }],
    ),
    ..CardRules::EMPTY
};
