// Complete Oracle and pinned XMage implementation.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Loyalty,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5467), 1)],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::draw(3), Instruction::discard(2)],
        ),
        ActivatedAbility::loyalty(
            -10,
            TargetPlan::NONE,
            &[Instruction::draw(3), Instruction::CreateEmblem(Card(5468))],
        ),
    ],
    ..CardRules::EMPTY
};
