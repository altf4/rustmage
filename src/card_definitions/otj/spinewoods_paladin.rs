pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(3)])],
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
