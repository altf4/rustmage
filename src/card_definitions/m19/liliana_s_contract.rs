// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(4), Instruction::lose_life(4)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(
                    StatValue::DistinctNames(CountFilter {
                        subtype: Some("Demon"),
                        ..CountFilter::controlled(0)
                    }),
                    4,
                ),
                event: &TriggerCondition::YOUR_UPKEEP,
            },
            &[Instruction::WinGame],
        ),
    ],
    ..CardRules::EMPTY
};
