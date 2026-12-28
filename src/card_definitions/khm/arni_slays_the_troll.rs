pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::creature_you_control()),
                TargetSpec {
                    rule: TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 1,
                        relation: 1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    min: 0,
                    max: 1,
                },
            ]),
            program: &[Instruction::Fight {
                source: 0,
                recipient: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::creature_you_control(),
                min: 0,
                max: 1,
            }),
            program: &[
                Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 1, 0, 0])),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
            )],
        },
    ],
    ..CardRules::EMPTY
};
