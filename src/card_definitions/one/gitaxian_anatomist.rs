pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(2),
            Instruction::Tap(Subject::Source),
            Instruction::Proliferate(AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
