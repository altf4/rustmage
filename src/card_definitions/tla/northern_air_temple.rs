// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::DrainLife {
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Shrine"),
                ..CountFilter::controlled(0)
            })),
            gain: DrainGain::SameAmount,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Shrine"])),
            &[Instruction::lose_and_gain_life(1)],
        ),
    ],
    ..CardRules::EMPTY
};
