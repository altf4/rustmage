pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::attack_with(1, AttackerFilter::Any),
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::AttackingCreatures),
        )],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
