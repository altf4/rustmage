pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::Modal(&[
                SpellMode {
                    text: "Target creature gets +2/+2 until end of turn.",
                    targets: one(TargetRule::Creature),
                    program: &[Instruction::Grow {
                        subject: Subject::Targets,
                        power: 2,
                        toughness: 2,
                    }],
                },
                SpellMode {
                    text: "Target creature gets -1/-1 until end of turn.",
                    targets: one(TargetRule::Creature),
                    program: &[Instruction::Grow {
                        subject: Subject::Targets,
                        power: -1,
                        toughness: -1,
                    }],
                },
                SpellMode {
                    text: "You gain 2 life.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
                },
            ])],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::Modal(&[
                SpellMode {
                    text: "Target creature gets +2/+2 until end of turn.",
                    targets: one(TargetRule::Creature),
                    program: &[Instruction::Grow {
                        subject: Subject::Targets,
                        power: 2,
                        toughness: 2,
                    }],
                },
                SpellMode {
                    text: "Target creature gets -1/-1 until end of turn.",
                    targets: one(TargetRule::Creature),
                    program: &[Instruction::Grow {
                        subject: Subject::Targets,
                        power: -1,
                        toughness: -1,
                    }],
                },
                SpellMode {
                    text: "You gain 2 life.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
                },
            ])],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: false,
            }],
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
