pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                object(PLANESWALKER_KIND),
            ])),
        ]),
        program: &[
            Instruction::PutCountersOnTargetGroup {
                group: 0,
                kind: CounterKind::MinusOne,
                amount: 1,
            },
            Instruction::DamageByGroup { first: 0, other: 3 },
        ],
    }],
    ..CardRules::EMPTY
};
