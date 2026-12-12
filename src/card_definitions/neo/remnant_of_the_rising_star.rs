const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::ControlledModifiedCreatures,
        minimum: 5,
    },
    stats: Stats {
        power: 5,
        toughness: 5,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::AtLeast {
                    value: &StatValue::ControlledModifiedCreatures,
                    minimum: 5,
                },
                keywords: Keywords::TRAMPLE,
            },
            StaticAbilityFragment::ScalingModifier(0, BONUS),
        ],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[BONUS],
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PermanentEntersYou {
                kinds: 1,
                nontoken: false,
                subtype: None,
                include_source: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::PayXReflexiveForEntrant { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersScaled {
                subject: Subject::Entering,
                kind: CounterKind::PlusOne,
                amount: AmountValue::ChosenX,
            }],
        },
    ],
    ..CardRules::EMPTY
};
