pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::SourceWasCast,
                keywords: Keywords::HASTE,
            },
            StaticAbilityFragment::SourceConditionalWard {
                condition: StatValue::SourceWasCast,
                ability: 0,
            },
        ],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 10)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacksDefendingPlayer,
            targets: one(TargetRule::DEFENDING_CREATURE),
            program: &[Instruction::FightSource],
        },
    ],
    ..CardRules::EMPTY
};
