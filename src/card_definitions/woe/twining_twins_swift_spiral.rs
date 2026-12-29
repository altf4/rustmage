pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility::ward::<1>()],
    extras: &CardExtras {
        adventure_spell: Some(Card(5562)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
