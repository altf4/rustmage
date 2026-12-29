pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::attack_with(1, AttackerFilter::WithCounters),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
