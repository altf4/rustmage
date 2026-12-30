pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Expend(4),
        &[Instruction::grow(Subject::Source, 2, 1)],
    )],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::Red, ChoiceColor::Green]),
            ManaCost::with_symbols(3, &[ChoiceColor::Red; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
