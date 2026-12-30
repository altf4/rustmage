// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlocked,
        &[Instruction::GrowCreaturesBlockingSource {
            power: -1,
            toughness: -1,
        }],
    )],
    ..CardRules::EMPTY
};
