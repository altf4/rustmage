pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksWithAtLeastOtherCreatures(2),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(6078), 1)],
    }],
    ..CardRules::EMPTY
};
