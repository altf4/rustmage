// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Targeted {
                    filter: &CastFilter::InstantSorcery,
                    target: CastTarget::Creature(CastRelation::Any),
                },
                ordinal: None,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfDiesWithCounters,
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::PutSavedCounters {
                from: TriggerObject::Source,
                subject: Subject::Targets,
            }],
        },
    ],
    ..CardRules::EMPTY
};
