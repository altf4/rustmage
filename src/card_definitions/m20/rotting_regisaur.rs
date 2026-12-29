pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::discard(1)],
    }],
    ..CardRules::EMPTY
};
