pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
