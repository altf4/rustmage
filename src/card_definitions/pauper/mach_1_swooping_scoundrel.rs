pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::SelfEntersOrYouGainLife),
        &[Instruction::surveil(1)],
    )],
    ..CardRules::EMPTY
};
