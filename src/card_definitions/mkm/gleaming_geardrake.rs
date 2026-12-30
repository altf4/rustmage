pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5296), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter::ARTIFACT,
                own_turn: false,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
