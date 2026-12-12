pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Connive {
            subject: Subject::Source,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};
