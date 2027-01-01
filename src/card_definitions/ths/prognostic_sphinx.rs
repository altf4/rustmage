pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::FLYING,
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
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacks,
        &[Instruction::scry(3)],
    )],
    ..CardRules::EMPTY
};
