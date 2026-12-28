pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::Ingenuity, 2),
            Instruction::PutHandFilteredUpTo {
                filter: SearchFilter::Artifact,
                maximum: AmountValue::SourceCounterQuantity(CounterKind::Ingenuity),
            },
        ],
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
