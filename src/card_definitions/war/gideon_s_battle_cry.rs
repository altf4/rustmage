pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PutControlledPermanentCounterBatch(&[(
                ControlledPermanentFilter {
                    all_kinds: 1,
                    ..ControlledPermanentFilter::ANY
                },
                CounterKind::PlusOne,
                1,
            )]),
            Instruction::May { skip: 1 },
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Gideon, the Oathsworn",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
