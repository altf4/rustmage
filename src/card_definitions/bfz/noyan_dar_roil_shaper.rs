pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: one(TargetRule::your_permanent(LAND_KIND)),
        program: &[
            Instruction::IfSubjectCanReceiveCounters {
                subject: Subject::Targets,
                skip: 3,
            },
            Instruction::may(2),
            Instruction::PaySubjectCounterPlacement {
                subject: Subject::Targets,
                player: PlayerSet::Controller,
                kind: CounterKind::PlusOne,
                amount: 3,
            },
            Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
        ],
    }],
    ..CardRules::EMPTY
};
