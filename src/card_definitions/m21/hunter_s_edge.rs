const UNCONTROLLED_CREATURE: TargetRule = TargetRule::OPPOSING_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(UNCONTROLLED_CREATURE),
        ]),
        &[
            Instruction::PutCountersOnTargetGroup {
                group: 0,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::power_damage(&[0], 1),
        ],
    ),
    ..CardRules::EMPTY
};
