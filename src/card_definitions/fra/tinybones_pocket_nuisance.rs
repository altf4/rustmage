pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::discard_from(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::Discarded {
                relation: CastRelation::Any,
                one_or_more: true,
            },
            &[Instruction::damage_players(PlayerSet::Opponent, 1)],
        ),
    ],
    ..CardRules::EMPTY
};
