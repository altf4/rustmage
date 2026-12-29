// Full Oracle and pinned XMage reviewed; typed costs, events and keyword contracts.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[Instruction::grow(Subject::Source, 0, 3)],
    )],
    activated: &[ActivatedAbility::saddle::<2>()],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
