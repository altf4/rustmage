// Front face from pinned Oracle and complete XMage; whole card remains gated.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::PROWESS],
    extras: &CardExtras {
        enters_prepared: true,
        prepared_spell: Some(Card(5461)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
