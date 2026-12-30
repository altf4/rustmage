pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::TAP_BLACK],
    entry: EntryTapped::Always,
    extras: &CardExtras {
        adventure_identity: Some("Midgar, City of Mako // Reactor Raid"),
        adventure_spell: Some(Card(5195)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
