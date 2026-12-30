// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(
                usize::MAX,
                TargetRule::Filtered {
                    base: &TargetRule::YOUR_CREATURE,
                    predicate: &TargetPredicate::Enchanted,
                },
            ),
            TargetSpec::up_to(
                1,
                TargetRule::Grouped {
                    base: &TargetRule::YOUR_CREATURE,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                },
            ),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[Instruction::power_damage(&[0, 1], 2)],
    ),
    ..CardRules::EMPTY
};
