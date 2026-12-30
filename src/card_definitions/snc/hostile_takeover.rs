pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::CREATURE),
            TargetSpec::up_to(
                1,
                TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                },
            ),
        ]),
        &[
            Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(1),
                toughness: Some(1),
            },
            Instruction::SelectGroup(1),
            Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(4),
                toughness: Some(4),
            },
            Instruction::damage_group(BattlefieldGroup::CREATURES, AmountValue::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};
