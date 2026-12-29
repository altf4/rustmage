// Complete printed behavior, directly authored and covered by paid rules scenarios.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::scry(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                Instruction::PutHandFiltered {
                    filter: SearchFilter::AllOf(&[
                        SearchFilter::Creature,
                        SearchFilter::Subtype("Hero"),
                        SearchFilter::ManaValue {
                            minimum: 0,
                            maximum: 3,
                        },
                    ]),
                    skip: 1,
                },
                Instruction::Skip(1),
                Instruction::draw(1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
