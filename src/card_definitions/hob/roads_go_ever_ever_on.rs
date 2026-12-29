// Complete Oracle text; pinned XMage inventory records absence of a card class.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::search(SearchSpec {
                    filter: SearchFilter::AllOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::Subtype("Plains"),
                    ]),
                    maximum: 2,
                    destination: SearchDestination::LinkedExile,
                    tapped: false,
                    reveal: false,
                }),
                Instruction::gain_life(2),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::ReturnOneLinkedExileToHand],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ReturnOneLinkedExileToHand],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[Instruction::ScheduleAttackTriggerThisTurn { ability: 4 }],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Plains"),
                    ..CountFilter::controlled(LAND_KIND)
                })),
                power: 1,
                toughness: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
