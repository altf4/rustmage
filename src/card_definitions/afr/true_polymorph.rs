const PERMANENT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1 | 16,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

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
