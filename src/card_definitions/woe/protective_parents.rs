pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
        program: &[Instruction::CreateRole {
            token: Card(5275),
            subject: Subject::Targets,
        }],
    }],
    ..CardRules::EMPTY
};
