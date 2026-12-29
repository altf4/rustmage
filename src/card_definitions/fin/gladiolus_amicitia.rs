pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Land,
            1,
            true,
        ))]),
        TriggeredAbility {
            condition: TriggerCondition::LANDFALL,
            targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
            program: &[
                Instruction::grow(Subject::Targets, 2, 2),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
