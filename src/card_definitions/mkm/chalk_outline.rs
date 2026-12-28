pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardsLeaveGraveyardKinds(1),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tokens(Card(5329), 1),
            Instruction::create_tokens(Card(5296), 1),
        ],
    }],
    ..CardRules::EMPTY
};
