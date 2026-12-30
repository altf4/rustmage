pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::CreateRole {
            token: Card(5319),
            subject: Subject::Targets,
        }],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
