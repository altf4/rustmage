// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseOpponentGainSame(AmountValue::Stat(
                StatValue::Count(CountFilter {
                    subtype: Some("Shrine"),
                    ..CountFilter::controlled(0)
                }),
            ))],
        },
        TriggeredAbility {
            condition: TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Shrine"])),
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseOpponentGainSame(AmountValue::Fixed(1))],
        },
    ],
    ..CardRules::EMPTY
};
