pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileUntilManaValueFreeCast {
            players: PlayerSet::Opponent,
            minimum: 5,
        }],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(5, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(5, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
