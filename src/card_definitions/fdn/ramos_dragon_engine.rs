// Direct typed behavior; complete Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::SpellColors,
        }],
    )],
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::PlusOne), 5)),
                ..ActivationCost::ZERO
            },
            &[Instruction::AddMana(ManaProduction::Fixed([
                2, 2, 2, 2, 2, 0,
            ]))],
        )
    }],
    ..CardRules::EMPTY
};
