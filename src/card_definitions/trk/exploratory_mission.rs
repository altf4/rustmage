// Oracle and official Star Trek release notes; pinned XMage class is absent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[
            Instruction::put_counters(Subject::Source, CounterKind::Quest, 1),
            Instruction::ExileUntilNonlandPlayThisTurn,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::SourceCounters(CounterKind::Quest)),
                minimum: 5,
                skip: 1,
            },
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 2)),
        ],
    )],
    ..CardRules::EMPTY
};
