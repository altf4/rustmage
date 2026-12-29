// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::surveil(1)],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurnAfterGraveyardDeparture,
        ..ActivatedAbility::tap(&[Instruction::create_tokens(Card(5290), 1)])
    }],
    ..CardRules::EMPTY
};
