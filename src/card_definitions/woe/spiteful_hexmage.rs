pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::CreateRole {
            token: Card(5263),
            subject: Subject::Targets,
        }],
    }],
    ..CardRules::EMPTY
};
