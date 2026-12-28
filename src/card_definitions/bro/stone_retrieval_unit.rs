pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tapped_tokens(
            Card::from_catalogue_id(6972),
            1,
        )],
    }],
    ..CardRules::EMPTY
};
