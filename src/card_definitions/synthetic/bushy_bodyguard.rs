pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::create_tokens(Card(5253), 1)],
        ),
        TriggeredAbility::enters(&[
            Instruction::Forage { skip: 1 },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
        ]),
    ],
    deck_limit: None,
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        offspring_copy: Some(Card(5253)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
