pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CreateTokensRepeatedEnteringWithCounters {
                    token: Card::from_catalogue_id(6068),
                    amount: AmountValue::Fixed(5),
                    kind: CounterKind::PlusOne,
                    counters: 2,
                },
                Instruction::TransformPermanents(TransformationFilter {
                    permanents: BattlefieldFilter {
                        kinds: 0,
                        relation: 0,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: Some("Incubator"),
                        max_mana: u32::MAX,
                    },
                    tokens_only: true,
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::ModifyPlayerCreatures {
                players: PlayerSet::Controller,
                power: 1,
                toughness: 1,
                keywords: Keywords::DOUBLE_STRIKE,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DestroyOtherPermanentsExcept {
                    kinds: 2 | 16,
                    subtype: "Phyrexian",
                },
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: false,
                    under_owner: true,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
