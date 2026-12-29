pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap(&[
        Instruction::PutControlledPermanentCounterBatch(&[(
            ControlledPermanentFilter {
                all_kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..ControlledPermanentFilter::ANY
            },
            CounterKind::PlusOne,
            1,
        )]),
    ])],
    ..CardRules::EMPTY
};
