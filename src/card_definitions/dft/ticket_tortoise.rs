// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::OpponentControlsMoreLands, 1),
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::create_tokens(Card(5302), 1)],
    )],
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};
