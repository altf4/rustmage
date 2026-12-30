// Both printed faces authored directly from complete Oracle and pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::ward::<2>()],
    extras: &CardExtras {
        adventure_identity: Some("Lake-town Mariners // Gone Fishing"),
        adventure_spell: Some(Card(5415)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
