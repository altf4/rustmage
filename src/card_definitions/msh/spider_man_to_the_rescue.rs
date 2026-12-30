// Complete frozen Oracle and full pinned Java, with success-gated reflexive targets.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH
        .union(Keywords::REACH)
        .union(Keywords::VIGILANCE),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::MayTapSourceReflexive { ability: 1 }]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::OTHER_CREATURE_YOU_CONTROL,
                predicate: &TargetPredicate::Nonattacking,
            }),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
        },
    ],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
