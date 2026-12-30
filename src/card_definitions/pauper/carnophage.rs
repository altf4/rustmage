pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may_pay_life(1, 1),
            Instruction::Skip(1),
            Instruction::Tap(Subject::Source),
        ],
    )],
    ..CardRules::EMPTY
};
