pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Count(CountFilter {
                subtype: Some("Swamp"),
                ..CountFilter::controlled(0)
            }),
        ))],
    }],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
