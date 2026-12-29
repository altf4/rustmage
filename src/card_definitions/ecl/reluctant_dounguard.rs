// Direct typed behavior; complete Oracle body and pinned XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    enters: Counters {
        minus_one: 2,
        plus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::SourceCounters(CounterKind::MinusOne), 1),
            event: &TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::RemoveSourceCounterIfAny {
            kind: CounterKind::MinusOne,
            skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};
