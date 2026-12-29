pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage_amount(AmountValue::Stat(
                StatValue::Count(CountFilter {
                    subtype: Some("Elemental"),
                    ..CountFilter::controlled(0)
                }),
            ))],
        },
        TriggeredAbility {
            condition: TriggerCondition::LANDFALL,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Elemental"),
            }),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::If {
                    guard: StepGuard::at_least(StatValue::CONTROLLER_LANDS, 8),
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
