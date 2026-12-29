// Complete pinned front-face rules; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::PROWESS],
    extras: &CardExtras {
        enters_prepared: true,
        prepared_spell: Some(Card(5460)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
