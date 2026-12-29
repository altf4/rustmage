pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            ..DepartureRule::YOUR_OTHER_PERMANENT_DIES
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
