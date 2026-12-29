pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::TAP_WHITE],
    entry: EntryTapped::Always,
    extras: &CardExtras {
        adventure_identity: Some("Ishgard, the Holy See // Faith & Grief"),
        adventure_spell: Some(Card(5196)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
