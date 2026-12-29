// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        x_symbols: 2,
        x_entry_counters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::dies(&[Instruction::Draw(
        PlayerSet::Controller,
        AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(4)),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
