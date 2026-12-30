pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Targeted {
                filter: &CastFilter::InstantSorcery,
                target: CastTarget::Creature(CastRelation::Any),
            },
            ordinal: None,
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
