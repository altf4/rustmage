// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::CreateCopyToken {
            subject: Subject::Source,
            amount: 1,
        }],
    )],
    ..CardRules::EMPTY
};
