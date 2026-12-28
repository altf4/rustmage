pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlocked,
        targets: TargetPlan::NONE,
        program: &[Instruction::Discard(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
