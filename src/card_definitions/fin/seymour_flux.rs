// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may_pay_life(1, 2),
            Instruction::draw(1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    )],
    ..CardRules::EMPTY
};
