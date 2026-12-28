pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::damage(3),
            Instruction::IfKicked { skip: 2 },
            Instruction::SelectGroup(1),
            Instruction::damage(3),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 0,
            colored: [0, 0, 0, 0, 0, 0],
        }),
        kicked_targets: Some(TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Any,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ])),
        kicker_additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificePermanents(2),
            filter: SacrificeFilter::LAND,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
