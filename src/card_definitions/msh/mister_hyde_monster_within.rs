// Direct complete typed Oracle implementation using the shared counter core.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Put a +1/+1 counter on Mister Hyde.",
                &[Instruction::put_counters(
                    Subject::Source,
                    CounterKind::PlusOne,
                    1,
                )],
            ),
            SpellMode::untargeted(
                "Remove a counter from a creature you control. If you do, draw a card.",
                &[Instruction::RemoveCreatureCounterThenDraw],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
