pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrDies,
        &[Instruction::create_tokens(Card(5302), 1)],
    )],
    ..CardRules::EMPTY
};
