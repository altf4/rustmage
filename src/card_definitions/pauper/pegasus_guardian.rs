pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::PermanentLeftBattlefieldThisTurn,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::create_tokens(Card(16565), 1)],
    )],
    extras: &CardExtras {
        adventure_identity: Some("Pegasus Guardian // Rescue the Foal"),
        adventure_spell: Some(Card(16549)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
