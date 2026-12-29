// Direct typed behavior from complete frozen Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::tap(&[Instruction::ExileTopPlay {
        player: PlayerSet::Controller,
        amount: AmountValue::SourcePower,
        next_turn: false,
    }])],
    extras: &CardExtras {
        activation_put_counters: &[(0, CounterKind::Stun, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
