// Direct typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::FLYING.union(Keywords::VIGILANCE))
                .when(StatValue::LifeLostThisTurn),
        )],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::PutSavedCounters {
                from: TriggerObject::Source,
                subject: Subject::Targets,
            }],
        },
    ],
    ..CardRules::EMPTY
};
