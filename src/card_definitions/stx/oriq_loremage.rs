pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::tap(&[
        Instruction::CaptureSearchResult,
        Instruction::search_required(SearchSpec {
            filter: SearchFilter::Any,
            maximum: 1,
            destination: SearchDestination::Graveyard,
            reveal: false,
            tapped: false,
        }),
        Instruction::IfSearchedCardHasKinds {
            kinds: INSTANT_OR_SORCERY,
            skip: 1,
        },
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
    ])],
    ..CardRules::EMPTY
};
