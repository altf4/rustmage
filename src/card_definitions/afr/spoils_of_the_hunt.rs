pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::TreasureManaSpent,
                power: 1,
                toughness: 0,
            },
            Instruction::power_damage(&[0], 1),
        ],
    ),
    ..CardRules::EMPTY
};
