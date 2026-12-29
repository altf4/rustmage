pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 7),
    keywords: Keywords::REACH,
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::Red; 2]),
            alternatives: &[
                ManaCost::with_symbols(4, &[ChoiceColor::Red, ChoiceColor::Green]),
                ManaCost::with_symbols(4, &[ChoiceColor::Green; 2]),
            ],
            modifier: DisguiseCostModifier::None,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
