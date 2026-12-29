pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::ControlledSubtypes(&["Wolf", "Werewolf"]),
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_UPKEEP,
                guard: StepGuard::at_least(
                    StatValue::CountUnion(&[
                        CountFilter {
                            subtype: Some("Wolf"),
                            ..CountFilter::controlled(0)
                        },
                        CountFilter {
                            subtype: Some("Werewolf"),
                            ..CountFilter::controlled(0)
                        },
                    ]),
                    3,
                ),
            },
            &[
                Instruction::BecomeDayNight(DayNight::Night),
                Instruction::TransformChosenControlledSubtypes(&["Human", "Werewolf"]),
            ],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
