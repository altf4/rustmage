pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(object(1 | PLANESWALKER_KIND)),
        program: &[Instruction::Damage(AmountValue::Stat(StatValue::PartySize))],
    }],
    ..CardRules::EMPTY
};
