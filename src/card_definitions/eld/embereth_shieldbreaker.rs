pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        has_rules_abilities: Some(false),
        adventure_identity: Some("Embereth Shieldbreaker // Battle Display"),
        adventure_spell: Some(Card(10484)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
