pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 6),
    keywords: Keywords::DEFENDER,
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
