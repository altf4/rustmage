pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacks,
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::AttackingCreatures),
            power: 1,
            toughness: 0,
        }],
    )],
    ..CardRules::EMPTY
};
