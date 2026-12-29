pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
