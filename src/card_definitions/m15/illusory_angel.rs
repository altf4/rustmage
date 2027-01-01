pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        self_cast_guard: StepGuard::at_least(StatValue::SpellsCastThisTurn, 1),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
