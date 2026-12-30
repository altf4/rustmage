pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::TAP_GREEN],
    extras: &CardExtras {
        adventure_identity: Some("Zanarkand, Ancient Metropolis // Lasting Fayth"),
        adventure_spell: Some(Card(5530)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
