// Full front-face mill and Elf-card condition, evaluated after the mill completes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::DEATHTOUCH,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrTransforms,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::If {
                    guard: StepGuard::Expression {
                        value: StatValue::Count(CountFilter {
                            subtype: Some("Elf"),
                            ..CountFilter::in_your_graveyard(0)
                        }),
                        minimum: Some(1),
                        maximum: None,
                    },
                    skip: 1,
                },
                Instruction::gain_life(2),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_FIRST_MAIN,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayMana {
                    cost: ManaCost {
                        colored: [0, 0, 1, 0, 0, 0],
                        generic: 0,
                    },
                    skip: 1,
                },
                Instruction::TransformSource,
            ],
        },
    ],
    ..CardRules::EMPTY
};
