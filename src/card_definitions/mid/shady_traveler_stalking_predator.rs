pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    extras: &CardExtras {
        bound_face: Some(DayNight::Day),
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
