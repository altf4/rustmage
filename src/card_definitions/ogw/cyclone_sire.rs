pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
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
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((0, 0)),
                    keywords: Keywords::HASTE,
                    ..AnimationSpec::PERMANENT
                },
            ),
        ],
    }],
    ..CardRules::EMPTY
};
