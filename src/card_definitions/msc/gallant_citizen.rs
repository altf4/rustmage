pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
