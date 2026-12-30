pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::create_tokens(Card(5246), 1),
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::up_to(2, TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
                Instruction::If {
                    guard: StepGuard::at_least(
                        StatValue::CountUnion(&[
                            CountFilter::in_your_graveyard(CREATURE_KIND),
                            CountFilter {
                                subtype: Some("Lesson"),
                                ..CountFilter::in_your_graveyard(0)
                            },
                        ]),
                        1,
                    ),
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
