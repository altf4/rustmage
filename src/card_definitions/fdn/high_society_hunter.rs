pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ]),
        TriggeredAbility::on_departure(
            DepartureRule::OTHER_CREATURE_DIES.nontoken(),
            &[Instruction::draw(1)],
        ),
    ],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
