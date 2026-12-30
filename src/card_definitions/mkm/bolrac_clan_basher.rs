const COMBAT_KEYWORDS: Keywords = Keywords::DOUBLE_STRIKE.union(Keywords::TRAMPLE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: COMBAT_KEYWORDS,
    extras: &CardExtras {
        disguise_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Red; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
