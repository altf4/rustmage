pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ManaSpent {
                minimum: 4,
                increment: false,
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::Noncreature,
                    ordinal: None,
                },
            },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::ManaSpent {
                minimum: 8,
                increment: false,
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::Noncreature,
                    ordinal: None,
                },
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                8,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
