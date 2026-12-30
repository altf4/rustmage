pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::OFFSPRING_COPY,
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            }],
        },
    ],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        offspring_cost: Some(generic(3)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
