pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PutControlledPermanentCounterBatch(&[(
                ControlledPermanentFilter {
                    all_kinds: CREATURE_KIND,
                    ..ControlledPermanentFilter::ANY
                },
                CounterKind::PlusOne,
                1,
            )]),
            Instruction::may(1),
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Gideon, the Oathsworn",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
