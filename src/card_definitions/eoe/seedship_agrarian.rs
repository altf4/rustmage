pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesTapped,
            &[Instruction::create_tokens(Card(5238), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
