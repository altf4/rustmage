pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ManaSpent,
        }],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Kicked,
            ordinal: None,
        },
        &[
            Instruction::MayPaySourceCounters {
                kind: CounterKind::PlusOne,
                amount: 2,
                skip: 1,
            },
            Instruction::COPY_SPELL,
        ],
    )],
    ..CardRules::EMPTY
};
