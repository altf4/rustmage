pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Multiple {
                value: &AmountValue::Stat(StatValue::NamedCount {
                    filter: CountFilter::controlled(CREATURE_KIND),
                    name: "Cleric of the Forward Order",
                }),
                factor: 2,
            },
        )],
    }],
    ..CardRules::EMPTY
};
