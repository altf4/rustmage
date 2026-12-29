pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrDies,
        &[Instruction::mill(PlayerSet::Controller, 2)],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
