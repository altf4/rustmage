pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileEachUntilNonlandCastRemainingFree { maximum_casts: 2 }],
    }],
    ..CardRules::EMPTY
};
