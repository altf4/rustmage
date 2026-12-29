pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::Colors(CountFilter::controlled(0)),
        ))],
    }],
    ..CardRules::EMPTY
};
