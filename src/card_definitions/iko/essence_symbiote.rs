pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureMutates,
        &[
            Instruction::put_counters(Subject::Event, CounterKind::PlusOne, 1),
            Instruction::gain_life(2),
        ],
    )],
    ..CardRules::EMPTY
};
