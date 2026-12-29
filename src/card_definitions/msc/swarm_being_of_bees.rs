pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    extras: &CardExtras {
        mayhem_cost: Some(ManaCost::BLACK),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
