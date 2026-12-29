pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::up_to(1, TargetRule::SPELL),
        ]),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: AmountValue::ChosenX,
            },
            Instruction::SelectGroup(1),
            Instruction::CounterUnlessPayScaled {
                amount: AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
                exile: false,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
