pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                rule: TargetRule::creature_you_control(),
                min: 0,
                max: 2,
            },
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Creature,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[Instruction::GroupPowerDamage {
            source: 0,
            recipient: 1,
        }],
    ),
    ..CardRules::EMPTY
};
