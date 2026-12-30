pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWithOthers,
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::White, ChoiceColor::Blue]),
            ManaCost::with_symbols(1, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
