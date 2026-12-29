// Endure uses all source counters at resolution, including departure LKI.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::other_enters_you(EntryPredicate::nontoken(CREATURE_KIND)),
            &[Instruction::Endure {
                recipient: EndureRecipient::Entering,
                amount: AmountValue::SourceTotalCounters,
                token: Card(5326),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
