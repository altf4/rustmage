// Only the spell uses this face. The physical card supplies the continuous effects.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    extras: &CardExtras {
        bestow_parent: Some(Card::from_catalogue_id(19523)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
