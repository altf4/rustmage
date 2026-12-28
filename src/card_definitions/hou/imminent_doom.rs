pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCastMatchingInitialSourceCounters {
            relation: CastRelation::You,
            kind: CounterKind::Doom,
        },
        targets: one(TargetRule::Any),
        program: &[
            Instruction::DamageScaled(AmountValue::CastSpellManaValue),
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Doom,
                amount: 1,
            },
        ],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Doom, 1)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
