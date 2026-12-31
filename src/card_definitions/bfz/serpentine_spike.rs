const DISTINCT_CREATURE: TargetSpec = TargetSpec::one(TargetRule::Grouped {
    base: &TargetRule::CREATURE,
    constraint: TargetGroupConstraint::DistinctOccurrences,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[DISTINCT_CREATURE; 3]),
        &[Instruction::DamageByGroupAmounts {
            amounts: &[2, 3, 4],
            exile_if_dies: Some(DamageExile::Creatures),
        }],
    ),
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
