pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(object(1 | 64)),
        program: &[Instruction::DamageScaled(AmountValue::Stat(
            StatValue::PartySize,
        ))],
    }],
    ..CardRules::EMPTY
};
