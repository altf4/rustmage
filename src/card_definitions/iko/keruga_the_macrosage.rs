pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::Draw(
        PlayerSet::Controller,
        AmountValue::OtherControlledPermanentsManaValueAtLeast(3),
    )])],
    extras: &CardExtras {
        companion: Some(CompanionCondition::MinimumNonlandManaValue(3)),
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
