pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 7),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    extras: &CardExtras {
        adventure_identity: Some("Stormkeld Vanguard // Bear Down"),
        adventure_spell: Some(Card(5206)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
