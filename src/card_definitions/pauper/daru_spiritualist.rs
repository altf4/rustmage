pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureSubtypeTargeted("Cleric"),
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Entering,
            power: 0,
            toughness: 2,
        }],
    }],
    ..CardRules::EMPTY
};
