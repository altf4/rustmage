pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(8111), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_UPKEEP,
                guard: StepGuard::at_least(
                    StatValue::Tokens(CountFilter::controlled(CREATURE_KIND)),
                    3,
                ),
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::may(1), Instruction::TransformSource],
        },
    ],
    ..CardRules::EMPTY
};
