pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: None,
            },
            &[Instruction::gain_life(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::Opponent,
                ordinal: None,
            },
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(2),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
