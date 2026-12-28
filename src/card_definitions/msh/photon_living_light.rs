// Nonphysical immutable back face of Monica Rambeau.
pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::HEXPROOF),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::Grow {
                subject: Subject::Source,
                power: 1,
                toughness: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::PutCreatureCounters {
                creatures: CreatureSet::OTHER_YOURS,
                kind: CounterKind::PlusOne,
                amount: 1,
                remember: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
