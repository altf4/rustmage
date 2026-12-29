pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
            TargetSpec::up_to(1, TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::PutCountersOnTargetGroup {
                group: 0,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::SelectGroup(1),
            Instruction::Tap(Subject::Targets),
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 1, 0, 0, 1, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
