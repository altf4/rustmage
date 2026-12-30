pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesBlocked,
            &[Instruction::LoseLife(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(2),
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksAndIsUnblocked,
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
