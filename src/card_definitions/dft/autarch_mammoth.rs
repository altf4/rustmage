// Full Oracle and pinned XMage reviewed; typed costs, events and keyword contracts.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacksWhileSaddled,
        &[Instruction::create_tokens(Card(5301), 1)],
    )],
    activated: &[ActivatedAbility::saddle::<5>()],
    ..CardRules::EMPTY
};
