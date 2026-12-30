pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::Opponent,
                ordinal: None,
            },
            &[Instruction::LoseLife(
                PlayerSet::DrawingPlayer,
                AmountValue::Fixed(1),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
