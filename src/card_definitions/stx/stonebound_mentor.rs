pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardsLeaveGraveyard(0),
        targets: TargetPlan::NONE,
        program: &[Instruction::scry(1)],
    }],
    ..CardRules::EMPTY
};
