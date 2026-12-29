// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    enters: Counters {
        plus_one: 0,
        minus_one: 6,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::SourceCounters(CounterKind::MinusOne), 1),
            event: &TriggerCondition::PermanentCardsEnterYourGraveyard,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::RemoveSourceCounterIfAny {
            kind: CounterKind::MinusOne,
            skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};
