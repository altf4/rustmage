pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5266), 1)],
    }],
    ..CardRules::EMPTY
};
