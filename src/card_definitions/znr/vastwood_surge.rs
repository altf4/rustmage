pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 2, true)),
            Instruction::IfKicked { skip: 1 },
            Instruction::PutControlledPermanentCounterBatch(&[(
                ControlledPermanentFilter {
                    all_kinds: CREATURE_KIND,
                    ..ControlledPermanentFilter::ANY
                },
                CounterKind::PlusOne,
                2,
            )]),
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
