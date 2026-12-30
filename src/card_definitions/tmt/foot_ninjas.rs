// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(3)])],
    extras: &CardExtras {
        sneak_costs: &[
            ManaCost::with_symbols(3, &[ChoiceColor::White]),
            ManaCost::with_symbols(3, &[ChoiceColor::Black]),
        ],
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(4, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
