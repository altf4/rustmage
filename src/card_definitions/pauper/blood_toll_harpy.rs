pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::Each,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
