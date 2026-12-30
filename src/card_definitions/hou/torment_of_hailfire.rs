pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SacrificeDiscardOrLoseLife {
            player: PlayerSet::Opponent,
            repetitions: AmountValue::ChosenX,
            life: 3,
            exclude_target: false,
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
