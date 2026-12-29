pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::ControlledSubtypes(&["Wolf", "Werewolf"]),
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_UPKEEP,
                guard: StepGuard::Expression {
                    value: StatValue::CountUnion(&[
                        CountFilter {
                            subtype: Some("Wolf"),
                            ..CountFilter::controlled(0)
                        },
                        CountFilter {
                            subtype: Some("Werewolf"),
                            ..CountFilter::controlled(0)
                        },
                    ]),
                    minimum: Some(3),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::BecomeDayNight(DayNight::Night),
                Instruction::TransformChosenControlledSubtypes(&["Human", "Werewolf"]),
            ],
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
