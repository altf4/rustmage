pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::TAP_RED],
    extras: &CardExtras {
        adventure_identity: Some("Lindblum, Industrial Regency // Mage Siege"),
        adventure_spell: Some(Card(5529)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
