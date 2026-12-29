pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::up_to(1, TargetRule::OPPOSING_CREATURE),
        ]),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
