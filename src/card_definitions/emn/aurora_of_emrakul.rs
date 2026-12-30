pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacks,
        &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(3),
        )],
    )],
    ..CardRules::EMPTY
};
