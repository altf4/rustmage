pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5247),
        1,
    )])],
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::White, ChoiceColor::Blue]),
            ManaCost::with_symbols(3, &[ChoiceColor::White; 2]),
        ],
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
