pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 8),
    keywords: Keywords::REACH,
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
        &[ChoiceColor::Green],
    ))],
    ..CardRules::EMPTY
};
