pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::LibrarySearched {
                relation: CastRelation::Opponent,
            },
            &[
                Instruction::sacrifice(PlayerSet::EventPlayer, SacrificeFilter::CREATURE, 1),
                Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(10)),
            ],
        ),
        TriggeredAbility::on_departure(
            DepartureRule::OTHER_CREATURE_DIES,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
