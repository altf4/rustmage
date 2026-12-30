// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ManaSpent {
            minimum: 0,
            increment: false,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Creature,
                ordinal: None,
            },
        },
        &[Instruction::AddCastEntryCounters {
            kind: CounterKind::PlusOne,
            amount: AmountValue::ColorsSpent,
        }],
    )],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ColorsSpent,
        }],
        cost_alternatives: &[
            ManaCost::with_symbols(2, &[ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
