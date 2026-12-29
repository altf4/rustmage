pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::grow(Subject::Entering, 2, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Entering,
                    keywords: Keywords::HASTE,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfCreatureDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnSourceAsEnchantment],
        },
    ],
    ..CardRules::EMPTY
};
