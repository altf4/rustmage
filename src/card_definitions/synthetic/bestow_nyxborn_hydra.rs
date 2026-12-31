// The Aura spell has the printed mana cost and name. The physical card's
// rules apply as it enters, including counters and the attachment bonus.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        bestow_parent: Some(Card::from_catalogue_id(18703)),
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
