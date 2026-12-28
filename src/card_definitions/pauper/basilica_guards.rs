pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayManaAlternatives {
                costs: &[
                    ManaCost {
                        generic: 0,
                        colored: [1, 0, 0, 0, 0, 0],
                    },
                    ManaCost {
                        generic: 0,
                        colored: [0, 0, 1, 0, 0, 0],
                    },
                ],
                skip: 1,
            },
            Instruction::DrainOpponents(1),
        ],
    }],
    ..CardRules::EMPTY
};
