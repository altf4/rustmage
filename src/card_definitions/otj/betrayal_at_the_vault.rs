pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::exactly(
                2,
                TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                },
            ),
        ]),
        &[Instruction::power_damage(&[0], 1)],
    ),
    ..CardRules::EMPTY
};
