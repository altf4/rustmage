pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfCast,
            &[Instruction::create_tokens(Card(13274), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfCycled,
            &[Instruction::create_tokens(Card(13274), 1)],
        ),
    ],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
