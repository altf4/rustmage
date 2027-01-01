pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::VIGILANCE)
        .union(Keywords::TRAMPLE)
        .union(Keywords::LIFELINK),
    extras: &CardExtras {
        bestow_parent: Some(Card(19593)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
