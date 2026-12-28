pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::Multiple {
                value: &AmountValue::Stat(StatValue::NamedCount {
                    filter: CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 1,
                        exclude: 0,
                        subtype: None,
                        other: false,
                        basic: false,
                        cards_only: false,
                    },
                    name: "Cleric of the Forward Order",
                }),
                factor: 2,
            },
        )],
    }],
    ..CardRules::EMPTY
};
