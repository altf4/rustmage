pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureMutates,
        &[
            Instruction::PutCountersOnEventPermanent {
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::gain_life(2),
        ],
    )],
    ..CardRules::EMPTY
};
