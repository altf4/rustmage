pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tokens(Card(5310), 3),
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
        ],
    }],
    ..CardRules::EMPTY
};
