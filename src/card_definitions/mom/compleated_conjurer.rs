pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTransforms,
        targets: TargetPlan::NONE,
        program: &[Instruction::exile_and_play_through_next_turn(1)],
    }],
    ..CardRules::EMPTY
};
