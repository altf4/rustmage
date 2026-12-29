pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::surveil(2)])],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        warp_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
