pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DrainLifeScaled(AmountValue::Stat(
            StatValue::Devotion(ChoiceColor::Black),
        ))],
    }],
    ..CardRules::EMPTY
};
