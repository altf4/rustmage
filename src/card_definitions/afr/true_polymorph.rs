const PERMANENT: TargetRule = TargetRule::ARTIFACT_OR_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(PERMANENT),
            TargetSpec::one(TargetRule::Grouped {
                base: &PERMANENT,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[Instruction::CopyTargetGroupsForIncarnation {
            recipient: 0,
            blueprint: 1,
        }],
    ),
    ..CardRules::EMPTY
};
