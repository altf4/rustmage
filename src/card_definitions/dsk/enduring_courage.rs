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
        TriggeredAbility::on_departure(
            DepartureRule::SELF_DIES_AS_CREATURE,
            &[Instruction::ReturnSourceAsEnchantment],
        ),
    ],
    ..CardRules::EMPTY
};
