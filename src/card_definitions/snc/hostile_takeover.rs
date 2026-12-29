pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            },
            TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::Creature,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                },
                min: 0,
                max: 1,
            },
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
            Instruction::damage_group(&[BattlefieldFilter::CREATURE], AmountValue::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};
