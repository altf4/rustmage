pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::HASTE).when(StatValue::SourceWasCast),
            ),
            StaticAbilityFragment::SourceConditionalWard {
                condition: StatValue::SourceWasCast,
                ability: 0,
            },
        ],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Ward),
            &[Instruction::counter_unless_pay::<10>(
                CounterSubject::Related,
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksDefendingPlayer,
            targets: one(TargetRule::DEFENDING_CREATURE),
            program: &[Instruction::FightSource],
        },
    ],
    ..CardRules::EMPTY
};
