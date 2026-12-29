pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::ReduceNextInstantSorceryCostThisTurn(AmountValue::SourcePower),
    ])],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            1,
            &[ChoiceColor::Blue, ChoiceColor::Blue, ChoiceColor::Red],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
