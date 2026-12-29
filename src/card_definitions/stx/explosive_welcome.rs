pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Any,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[
            Instruction::DamageByGroup { first: 5, other: 3 },
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 3)),
        ],
    ),
    ..CardRules::EMPTY
};
