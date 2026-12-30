pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::OptionalWheel {
                amount: 7,
                shuffle: true,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Blue; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
