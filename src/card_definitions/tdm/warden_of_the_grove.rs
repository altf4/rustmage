// Endure uses all source counters at resolution, including departure LKI.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::other_enters_you(EntryPredicate::nontoken(CREATURE_KIND)),
            targets: TargetPlan::NONE,
            program: &[Instruction::Endure {
                recipient: EndureRecipient::Entering,
                amount: AmountValue::SourceTotalCounters,
                token: Card(5326),
            }],
        },
    ],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    ..CardRules::EMPTY
};
