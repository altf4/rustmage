pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        bound_face: Some(DayNight::Day),
        flash_surcharge: Some(generic(2)),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
