// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost::with_symbols(
            4,
            &[ChoiceColor::White],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
