// The physical enchantment supplies the static abilities on the battlefield.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    extras: &CardExtras {
        bestow_parent: Some(Card::from_catalogue_id(19555)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
