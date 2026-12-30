pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::OPPOSING_CREATURE_DIES,
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::gain_life(1),
        ],
    )],
    ..CardRules::EMPTY
};
