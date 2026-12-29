pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility::TAP_BLUE],
    extras: &CardExtras {
        adventure_identity: Some("Jidoor, Aristocratic Capital // Overture"),
        adventure_spell: Some(Card(5528)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
