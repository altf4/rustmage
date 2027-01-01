pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::REACH,
    extras: &CardExtras {
        bestow_parent: Some(Card::from_catalogue_id(19780)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
