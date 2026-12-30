pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ScryOrSurveil,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
