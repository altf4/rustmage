pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SourceCombatDamageToPlayer,
            guard: StepGuard::Expression {
                value: StatValue::Sum(&[
                    StatValue::HasColor {
                        filter: CountFilter {
                            zone: CountZone::Battlefield,
                            relation: 0,
                            kind: 0,
                            exclude: 0,
                            subtype: None,
                            other: false,
                            basic: false,
                            cards_only: false,
                        },
                        color: ChoiceColor::Blue,
                    },
                    StatValue::HasColor {
                        filter: CountFilter {
                            zone: CountZone::Battlefield,
                            relation: 0,
                            kind: 0,
                            exclude: 0,
                            subtype: None,
                            other: false,
                            basic: false,
                            cards_only: false,
                        },
                        color: ChoiceColor::Red,
                    },
                ]),
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::discard_up_to_draw(1)],
    }],
    ..CardRules::EMPTY
};
