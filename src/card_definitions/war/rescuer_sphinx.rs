pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::ReturnControlledNonlandForCounter(
            CounterKind::PlusOne,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
