pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
            &[
                Instruction::put_counters(Subject::Source, CounterKind::Time, 1),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::SourceCounterQuantity(CounterKind::Time),
                    minimum: 7,
                    skip: 2,
                },
                Instruction::RemoveAllSourceCounters(CounterKind::Time),
                Instruction::damage_players(PlayerSet::Controller, 20),
            ],
        ),
        TriggeredAbility::DELAYED_SPELL_COPY,
    ],
    activated: &[ActivatedAbility::tap(&[
        Instruction::CopyNextInstantSorcery { ability: 1 },
    ])],
    ..CardRules::EMPTY
};
