pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardsLeaveGraveyard(1),
        &[
            Instruction::create_tokens(Card(5329), 1),
            Instruction::create_tokens(Card(5296), 1),
        ],
    )],
    ..CardRules::EMPTY
};
