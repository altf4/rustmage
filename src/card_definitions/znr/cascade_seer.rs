pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ScryScaled(AmountValue::Stat(
            StatValue::PartySize,
        ))],
    }],
    ..CardRules::EMPTY
};
