pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        bound_face: Some(DayNight::Day),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
