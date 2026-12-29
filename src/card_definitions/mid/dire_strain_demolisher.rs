pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 7),
    triggers: &[TriggeredAbility::ward::<3>()],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
