pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrDies,
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    ..CardRules::EMPTY
};
