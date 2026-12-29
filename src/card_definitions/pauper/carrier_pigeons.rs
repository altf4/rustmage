pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::schedule_next(TriggerStep::Upkeep, 1)]),
        TriggeredAbility::untargeted(TriggerCondition::Reflexive, &[Instruction::draw(1)]),
    ],
    ..CardRules::EMPTY
};
