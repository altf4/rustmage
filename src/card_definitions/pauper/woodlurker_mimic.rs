pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Colors {
                    filter: &CastFilter::Any,
                    mask: 16,
                },
                mask: 4,
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::SetBaseStats {
                subject: Subject::Source,
                power: Some(4),
                toughness: Some(5),
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::WITHER,
            },
        ],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 1,
            colored: [0, 0, 0, 0, 1, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
