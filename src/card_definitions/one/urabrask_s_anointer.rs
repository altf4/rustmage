pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::ControlledPermanentsWithCounter(CounterKind::Oil),
        ))],
    }],
    ..CardRules::EMPTY
};
