pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::PutTargetsBeneathTop(AmountValue::Stat(
            StatValue::Count(CountFilter {
                subtype: Some("Plains"),
                ..CountFilter::controlled(LAND_KIND)
            }),
        ))],
    }],
    ..CardRules::EMPTY
};
