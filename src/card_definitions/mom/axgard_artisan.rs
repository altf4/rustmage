pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::FirstSelfCountersAddedThisTurn {
            kind: CounterKind::PlusOne,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    )],
    ..CardRules::EMPTY
};
