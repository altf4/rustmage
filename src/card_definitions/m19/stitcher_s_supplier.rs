// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrDies,
        &[Instruction::mill(PlayerSet::Controller, 3)],
    )],
    ..CardRules::EMPTY
};
