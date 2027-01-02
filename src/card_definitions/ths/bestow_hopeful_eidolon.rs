pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::LIFELINK,
    extras: &CardExtras {
        bestow_parent: Some(Card::from_catalogue_id(19768)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
