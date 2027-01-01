pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::ControlPermanentColors(
            colors::GREEN | colors::BLUE,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
