// Draft typed behavior; remains gated pending complete rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::SourceUnprepared,
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::PrepareSource],
    )],
    extras: &CardExtras {
        prepared_spell: Some(Card(5441)),
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Green])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
