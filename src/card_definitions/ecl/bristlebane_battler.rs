// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    enters: Counters {
        plus_one: 0,
        minus_one: 5,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::at_least(StatValue::SourceCounters(CounterKind::MinusOne), 1),
                event: &TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
            },
            &[Instruction::RemoveSourceCounterIfAny {
                kind: CounterKind::MinusOne,
                skip: 0,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
