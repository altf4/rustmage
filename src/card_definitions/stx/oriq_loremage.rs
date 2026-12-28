pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CaptureSearchResult,
            Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Graveyard,
                reveal: false,
                tapped: false,
            }),
            Instruction::IfSearchedCardHasKinds { kinds: 12, skip: 1 },
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};
