pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(2)])],
    extras: &CardExtras {
        warp_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
