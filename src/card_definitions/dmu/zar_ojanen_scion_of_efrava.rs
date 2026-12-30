pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesTapped,
        &[Instruction::PutControlledCreatureCountersBelowToughness {
            threshold: AmountValue::Stat(StatValue::ControllerDomain),
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    )],
    ..CardRules::EMPTY
};
