pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfOffspring,
        &[Instruction::create_tokens(Card(5283), 1)],
    )],
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::tap(&[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )]),
    ],
    deck_limit: None,
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        offspring_copy: Some(Card(5283)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
