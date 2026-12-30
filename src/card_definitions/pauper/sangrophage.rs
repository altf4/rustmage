pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may_pay_life(2, 1),
            Instruction::Skip(1),
            Instruction::Tap(Subject::Source),
        ],
    )],
    ..CardRules::EMPTY
};
