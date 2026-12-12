pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacksAlone(&["Samurai", "Warrior"]),
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Entering,
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};
