pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::tap(&[
        Instruction::put_counters(Subject::Source, CounterKind::Ingenuity, 2),
        Instruction::PutHandFilteredUpTo {
            filter: SearchFilter::Artifact,
            maximum: AmountValue::SourceCounterQuantity(CounterKind::Ingenuity),
        },
    ])],
    ..CardRules::EMPTY
};
