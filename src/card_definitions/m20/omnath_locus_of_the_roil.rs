pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
                CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Elemental"),
                    basic: false,
                    other: false,
                    cards_only: false,
                },
            )))],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandEntersYou,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Elemental"),
            }),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::If {
                    guard: StepGuard::Expression {
                        value: StatValue::Count(CountFilter {
                            zone: CountZone::Battlefield,
                            relation: 0,
                            kind: 2,
                            exclude: 0,
                            subtype: None,
                            basic: false,
                            other: false,
                            cards_only: false,
                        }),
                        minimum: Some(8),
                        maximum: None,
                    },
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
