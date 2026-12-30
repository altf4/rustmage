pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Put a +1/+1 counter on this creature.",
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        SpellMode::untargeted(
            "Search your library for a basic land card, reveal it, then shuffle and put that card on top.",
            &[Instruction::search(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 1,
                destination: SearchDestination::Top,
                tapped: false,
                reveal: true,
            })],
        ),
    ])])],
    ..CardRules::EMPTY
};
