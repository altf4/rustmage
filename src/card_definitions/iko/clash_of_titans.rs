pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Creature,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[Instruction::Fight {
            source: 0,
            recipient: 1,
        }],
    ),
    ..CardRules::EMPTY
};
