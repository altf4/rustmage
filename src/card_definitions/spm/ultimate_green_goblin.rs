pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::discard(1),
            Instruction::create_tokens(Card(5302), 1),
        ],
    )],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::Black, ChoiceColor::Red]),
            ManaCost::with_symbols(1, &[ChoiceColor::Black; 2]),
        ],
        mayhem_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
        mayhem_cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Black])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
