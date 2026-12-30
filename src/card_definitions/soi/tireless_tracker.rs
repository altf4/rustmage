pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[Instruction::investigate(Card::from_catalogue_id(5296), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                own_turn: false,
                filter: SacrificeFilter {
                    subtype: Some("Clue"),
                    ..SacrificeFilter::ANY
                },
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
