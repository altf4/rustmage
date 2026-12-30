pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InstantSorceryCastOrCopied(CastRelation::Opponent),
        &[Instruction::LoseLife(
            PlayerSet::EventPlayer,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
