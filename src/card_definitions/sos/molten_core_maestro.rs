// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ManaSpent {
            minimum: 0,
            increment: false,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpent,
                minimum: 5,
                skip: 1,
            },
            Instruction::AddManaScaled {
                color: ChoiceColor::Red,
                amount: AmountValue::SourcePower,
            },
        ],
    )],
    ..CardRules::EMPTY
};
