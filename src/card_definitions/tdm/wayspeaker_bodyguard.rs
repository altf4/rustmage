// Direct typed ETB recovery and second-cast trigger from the complete sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: PERMANENT_KINDS,
                nonland: true,
                max_mana: 2,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: Some(2),
            },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
    ],
    ..CardRules::EMPTY
};
