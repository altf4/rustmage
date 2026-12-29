// Direct typed rules from pinned Oracle and XMage; gated pending tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::SourceUnprepared,
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::PrepareSource],
    )],
    extras: &CardExtras {
        prepared_spell: Some(Card(5448)),
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
