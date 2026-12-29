// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 2),
    extras: &CardExtras {
        spectacle_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
