pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::PutCreatureCounters {
                creatures: CreatureSet::YOURS,
                kind: CounterKind::PlusOne,
                amount: 2,
                remember: false,
            },
            Instruction::Skip(1),
            Instruction::PutCreatureCounters {
                creatures: CreatureSet::YOURS,
                kind: CounterKind::PlusOne,
                amount: 1,
                remember: false,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 4,
            ..ManaCost::ZERO
        }),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
