pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Scried,
        targets: one(TargetRule::Any),
        program: &[Instruction::may_pay_generic::<2>(1), Instruction::damage(2)],
    }],
    ..CardRules::EMPTY
};
