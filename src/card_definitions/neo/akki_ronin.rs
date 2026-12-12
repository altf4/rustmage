pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacksAlone(&["Samurai", "Warrior"]),
        targets: TargetPlan::NONE,
        program: &[Instruction::DiscardUpToDraw { maximum: 1 }],
    }],
    ..CardRules::EMPTY
};
