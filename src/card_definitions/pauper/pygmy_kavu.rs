pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DrawScaled(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::CountWithColors {
                filter: CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 1,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    other: false,
                    basic: false,
                    cards_only: false,
                },
                mask: 4,
            }),
        )],
    }],
    ..CardRules::EMPTY
};
