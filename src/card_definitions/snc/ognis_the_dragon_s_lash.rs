pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureAttacksWithKeyword(Keywords::HASTE),
        &[Instruction::create_tapped_tokens(
            Card::from_catalogue_id(5302),
            1,
        )],
    )],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::Black, ChoiceColor::Red, ChoiceColor::Red]),
            ManaCost::with_symbols(
                1,
                &[ChoiceColor::Black, ChoiceColor::Red, ChoiceColor::Green],
            ),
            ManaCost::with_symbols(1, &[ChoiceColor::Red; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
