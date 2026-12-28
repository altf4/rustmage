pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrDies,
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::create_tokens(Card(5302), 1)],
    }],
    ..CardRules::EMPTY
};
