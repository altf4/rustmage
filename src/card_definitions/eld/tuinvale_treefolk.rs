pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    extras: &CardExtras {
        adventure_identity: Some("Tuinvale Treefolk // Oaken Boon"),
        adventure_spell: Some(Card::from_catalogue_id(10547)),
        has_rules_abilities: Some(false),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
