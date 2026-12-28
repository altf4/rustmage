pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::Each,
            AmountValue::Fixed(3),
        )],
    }],
    ..CardRules::EMPTY
};
