pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::MayPayManaAlternatives {
                    costs: &[
                        ManaCost::with_symbols(0, &[ChoiceColor::Red; 2]),
                        ManaCost::with_symbols(0, &[ChoiceColor::Red, ChoiceColor::White]),
                        ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
                    ],
                    skip: 1,
                },
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::DOUBLE_STRIKE,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
