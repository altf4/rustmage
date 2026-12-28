pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::NamedCount {
                        filter: CountFilter {
                            zone: CountZone::Battlefield,
                            relation: 0,
                            kind: 1,
                            exclude: 0,
                            subtype: None,
                            other: false,
                            basic: false,
                            cards_only: false,
                        },
                        name: "Bogbrew Witch",
                    },
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: -4,
                toughness: -4,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: -1,
                toughness: -1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
