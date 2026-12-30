// Direct typed behavior from the complete Oracle body and pinned XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::Attacked,
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::ExileTopChoosePlay {
            amount: AmountValue::Fixed(2),
            next_turn: true,
        }],
    )],
    ..CardRules::EMPTY
};
