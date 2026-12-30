pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Ice, 4)],
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            filter: CastFilter::InstantSorcery,
            relation: CastRelation::You,
            ordinal: None,
        },
        &[
            Instruction::RemoveSourceCounterIfAny {
                kind: CounterKind::Ice,
                skip: 0,
            },
            Instruction::If {
                guard: StepGuard::at_most(StatValue::SourceCounters(CounterKind::Ice), 0),
                skip: 1,
            },
            Instruction::TransformSource,
        ],
    )],
    ..CardRules::EMPTY
};
