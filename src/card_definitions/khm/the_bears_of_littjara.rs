pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(9297),
                amount: 1,
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Filtered {
                    base: &TargetRule::creature_you_control(),
                    predicate: &TargetPredicate::Subtype("Shapeshifter"),
                },
                min: 0,
                max: usize::MAX,
            }),
            program: &[Instruction::SetBaseStatsPermanent {
                subject: Subject::Targets,
                power: Some(4),
                toughness: Some(4),
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::Single(TargetSpec {
                rule: object(1 | 64),
                min: 0,
                max: 1,
            }),
            program: &[Instruction::PermanentsDealPowerDamageAtLeast {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                exclude_source: false,
                minimum: 4,
            }],
        },
    ],
    ..CardRules::EMPTY
};
