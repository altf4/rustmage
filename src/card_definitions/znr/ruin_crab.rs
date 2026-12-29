pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: TargetPlan::NONE,
        program: &[Instruction::mill(PlayerSet::Opponent, 3)],
    }],
    ..CardRules::EMPTY
};
