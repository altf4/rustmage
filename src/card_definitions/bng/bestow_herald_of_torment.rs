pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        bestow_parent: Some(Card(19628)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
