pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: InitialCounters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentSpellTargetsControlledCreatureWithCounter(CounterKind::PlusOne),
        &[Instruction::create_tokens(Card::from_catalogue_id(5249), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
