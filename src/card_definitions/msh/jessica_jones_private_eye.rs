// Direct typed behavior from complete frozen Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::tap(&[Instruction::exile_for_play(
        AmountValue::SourcePower,
        ExileWindow::ThisTurn,
    )])],
    extras: &CardExtras {
        activation_put_counters: &[(0, CounterKind::Stun, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
