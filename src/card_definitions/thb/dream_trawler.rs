pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: None,
            },
            &[Instruction::grow(Subject::Source, 1, 0)],
        ),
        TriggeredAbility::attacks(&[Instruction::draw(1)]),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::ZERO
        },
        &[
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::HEXPROOF,
            },
            Instruction::Tap(Subject::Source),
        ],
    )],
    ..CardRules::EMPTY
};
