pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::DrawAndLoseLife(
        AmountValue::Stat(StatValue::Count(CountFilter {
            subtype: Some("Vampire"),
            ..CountFilter::controlled(0)
        })),
    )])],
    ..CardRules::EMPTY
};
