pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 0),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(2)])],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        x_symbols: 1,
        x_entry_counters: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
