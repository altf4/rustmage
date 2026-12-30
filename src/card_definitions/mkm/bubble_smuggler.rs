// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost::with_symbols(
            5,
            &[ChoiceColor::Blue],
        ))),
        as_turned_face_up_counters: &[(CounterKind::PlusOne, TurnUpCounterAmount::Fixed(4))],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
