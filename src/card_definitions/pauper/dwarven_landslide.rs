pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[
            Instruction::DESTROY,
            Instruction::IfKicked { skip: 2 },
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
        kicked_targets: Some(TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::LAND),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::LAND,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ])),
        kicker_additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
