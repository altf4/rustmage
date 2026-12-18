const fn boost(number: u16) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::Chapter { number },
        targets: one(TargetRule::Creature),
        program: &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::GrowScaled {
                subject: Subject::Targets,
                amount: AmountValue::SourceCounterQuantity(CounterKind::Lore),
                power: 1,
                toughness: 0,
            },
        ],
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        boost(1),
        boost(2),
        boost(3),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 4 },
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
    ],
    ..CardRules::EMPTY
};
