pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_pay_life(1, 1),
            Instruction::Skip(1),
            Instruction::Tap(Subject::Source),
        ],
    }],
    ..CardRules::EMPTY
};
