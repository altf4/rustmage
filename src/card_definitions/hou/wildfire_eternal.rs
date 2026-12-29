pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesBlocked,
            &[Instruction::LoseLife(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(4),
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksAndIsUnblocked,
            &[Instruction::CastFilteredHandFree(
                CastFilter::InstantSorcery,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
