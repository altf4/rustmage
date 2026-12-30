pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5241),
        1,
    )])],
    extras: &CardExtras {
        warp_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
