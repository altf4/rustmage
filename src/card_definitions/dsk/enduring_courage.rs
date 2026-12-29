pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
            &[
                Instruction::grow(Subject::Entering, 2, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Entering,
                    keywords: Keywords::HASTE,
                },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                ..DepartureRule::CREATURE_DIES
            }),
            &[Instruction::ReturnSourceAsEnchantment],
        ),
    ],
    ..CardRules::EMPTY
};
