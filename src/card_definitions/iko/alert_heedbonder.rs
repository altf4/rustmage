pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                Keywords::VIGILANCE,
            )),
        )],
    )],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::White, ChoiceColor::Green]),
            ManaCost::with_symbols(1, &[ChoiceColor::Green; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
