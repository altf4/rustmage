pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[
                CastFilter::Subtype("Spirit"),
                CastFilter::Subtype("Arcane"),
            ]),
            ordinal: None,
        },
        &[
            Instruction::may(1),
            Instruction::put_counters(Subject::Source, CounterKind::Ki, 1),
        ],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(1)),
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::SourceCounterCost {
                kind: CounterKind::Ki,
            },
            Instruction::TargetsExactlyX,
            Instruction::Tap(Subject::Targets),
        ],
    )],
    ..CardRules::EMPTY
};
