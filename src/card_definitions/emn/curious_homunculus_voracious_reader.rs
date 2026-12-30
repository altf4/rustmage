// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras::TRANSFORMING,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colorless(1),
            quality: &ManaQuality::restricted(ManaRestriction::InstantSorcery),
        },
    )])],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::YOUR_UPKEEP,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter::in_your_graveyard(INSTANT_OR_SORCERY)),
                3,
            ),
        },
        &[Instruction::TransformSource],
    )],
    ..CardRules::EMPTY
};
