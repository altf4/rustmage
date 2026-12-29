pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    extras: &CardExtras {
        adventure_identity: Some("Rosethorn Acolyte // Seasonal Ritual"),
        adventure_spell: Some(Card::from_catalogue_id(10540)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
