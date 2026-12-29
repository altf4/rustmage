pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5323), 1)]),
        TriggeredAbility::on_departure(
            DepartureRule::YOUR_OTHER_CREATURE_DIES,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
