const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::ControlledModifiedCreatures,
        minimum: 5,
    },
    5,
    5,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::TRAMPLE).when(
                StatValue::AtLeast {
                    value: &StatValue::ControlledModifiedCreatures,
                    minimum: 5,
                },
            )),
            StaticAbilityFragment::ScalingModifier(BONUS),
        ],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
            &[Instruction::PayXReflexiveForEntrant { ability: 1 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::PutCounters {
                subject: Subject::Entering,
                kind: CounterKind::PlusOne,
                amount: AmountValue::ChosenX,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
