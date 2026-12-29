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
            program: &[Instruction::grow(Subject::Source, 1, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::YOUR_OTHER_CREATURES,
                CounterKind::PlusOne,
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
