// Complete Oracle body authored from the paired pinned XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::REACH.union(Keywords::FLASH),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::other_enters_you(EntryPredicate::CreatureWithoutSubtype("Human")),
            &[
                Instruction::may(1),
                Instruction::PayXReflexive { ability: 1 },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::ChosenX,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
