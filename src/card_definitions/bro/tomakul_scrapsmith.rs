pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Controller, 3),
        Instruction::RecoverMilled {
            filter: MilledFilter::Kinds(ARTIFACT_KIND),
            skip: 1,
        },
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
    ])],
    ..CardRules::EMPTY
};
