// Direct typed behavior from pinned Oracle and XMage sources.
const SQUIRRELS: CountFilter = CountFilter {
    subtype: Some("Squirrel"),
    other: true,
    ..CountFilter::controlled(0)
};
const FOOD: CountFilter = CountFilter {
    subtype: Some("Food"),
    ..SQUIRRELS
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::Stat(StatValue::CountUnion(&[SQUIRRELS, FOOD])),
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Squirrel", "Food"])),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
