const OPPOSING_CREATURE: TargetRule = TargetRule::OPPOSING_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(OPPOSING_CREATURE),
            TargetSpec::one(TargetRule::Grouped {
                base: &OPPOSING_CREATURE,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[Instruction::power_damage(&[0], 1)],
    ),
    ..CardRules::EMPTY
};
