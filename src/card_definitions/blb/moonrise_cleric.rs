pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::attacks(&[Instruction::gain_life(1)])],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(1, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
