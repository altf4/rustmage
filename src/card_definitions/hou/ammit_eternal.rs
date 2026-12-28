pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(PlayerSet::EventPlayer, 3)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::Opponent,
                filter: CastFilter::Any,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::MinusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SourceCombatDamageToPlayer,
            targets: TargetPlan::NONE,
            program: &[Instruction::RemoveAllSourceCounters(CounterKind::MinusOne)],
        },
    ],
    ..CardRules::EMPTY
};
