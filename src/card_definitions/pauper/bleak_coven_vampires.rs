pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Expression {
                value: StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 16,
                    exclude: 0,
                    subtype: None,
                    other: false,
                    basic: false,
                    cards_only: false,
                }),
                minimum: Some(3),
                maximum: None,
            },
        },
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[
            Instruction::LoseLife(PlayerSet::Targeted, 4),
            Instruction::GainLife(PlayerSet::Controller, 4),
        ],
    }],
    ..CardRules::EMPTY
};
