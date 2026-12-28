pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(
            Card::from_catalogue_id(12307),
            1,
        )],
    }],
    ..CardRules::EMPTY
};
