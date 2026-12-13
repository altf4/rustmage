pub(in crate::cards) const RULES: CardRules = CardRules {
    keywords: Keywords::FLASH,
    effect: Effect::Creature(5, 3),
    extras: &CardExtras {
        self_cast_guard: StepGuard::CreatureDied,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
