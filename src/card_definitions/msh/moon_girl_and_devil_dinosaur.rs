pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: Some(2),
            },
            &[
                Instruction::SetBaseStats {
                    subject: Subject::Source,
                    power: Some(6),
                    toughness: Some(6),
                },
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::YOUR_ARTIFACT_ENTERS),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
