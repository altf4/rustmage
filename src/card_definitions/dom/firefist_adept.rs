pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Count(CountFilter {
                subtype: Some("Wizard"),
                ..CountFilter::controlled(0)
            }),
        ))],
    }],
    ..CardRules::EMPTY
};
