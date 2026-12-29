pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::CHANGELING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::Changeling],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Targeted {
                    filter: &CastFilter::InstantSorcery,
                    target: CastTarget::Permanent {
                        kinds: 0,
                        relation: CastRelation::You,
                        other: true,
                    },
                },
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyOneOtherControlledCastTarget],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDiscardedByOpponentEffect,
            targets: one(TargetRule::PERMANENT),
            program: &[Instruction::CreateCopyToken {
                subject: Subject::Targets,
                amount: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
