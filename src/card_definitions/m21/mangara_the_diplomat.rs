pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::LIFELINK,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CreaturesAttackYouOrPlaneswalkersAtLeast(2),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::Opponent,
                filter: CastFilter::Any,
                ordinal: Some(2),
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
