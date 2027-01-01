pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Count(CountFilter {
                subtype: Some("Mountain"),
                ..CountFilter::controlled(LAND_KIND)
            }),
        ))],
    }],
    ..CardRules::EMPTY
};
