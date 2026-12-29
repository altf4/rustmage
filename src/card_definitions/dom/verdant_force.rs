pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(6979), 1)],
    }],
    ..CardRules::EMPTY
};
