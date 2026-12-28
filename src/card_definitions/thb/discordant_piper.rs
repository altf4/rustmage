pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(
            Card::from_catalogue_id(10344),
            1,
        )],
    }],
    ..CardRules::EMPTY
};
