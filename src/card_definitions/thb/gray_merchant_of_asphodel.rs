pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DrainLifeScaled(AmountValue::Devotion(
            ChoiceColor::Black,
        ))],
    }],
    ..CardRules::EMPTY
};
