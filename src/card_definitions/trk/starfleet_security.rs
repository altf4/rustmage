// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfDies,
            guard: StepGuard::YourTurn,
        },
        &[Instruction::create_tokens(Card(5296), 1)],
    )],
    ..CardRules::EMPTY
};
