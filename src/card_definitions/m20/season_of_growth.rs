pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureEnters {
                relation: CastRelation::You,
                other: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::scry(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Targeted {
                    filter: &CastFilter::Any,
                    target: CastTarget::Creature(CastRelation::You),
                },
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
