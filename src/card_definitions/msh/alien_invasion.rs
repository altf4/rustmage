// Creation completes, then counters are put on the exact resulting tokens, then the source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CreateTokensWithCounters {
                token: Card(5395),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::SourceCounterQuantity(CounterKind::Invasion),
            },
            Instruction::put_counters(Subject::Source, CounterKind::Invasion, 1),
        ],
    }],
    ..CardRules::EMPTY
};
