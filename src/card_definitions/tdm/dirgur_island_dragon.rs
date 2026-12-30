pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::ward::<2>()],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Dirgur Island Dragon // Skimming Strike"),
        omen_spell: Some(Card(5226)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
