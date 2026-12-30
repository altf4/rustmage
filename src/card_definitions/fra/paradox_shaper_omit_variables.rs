// Direct typed rules from pinned Oracle and XMage; gated pending tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::SourceUnprepared,
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::PrepareSource],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(TargetRule::in_your_graveyard(0)),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    )],
    extras: &CardExtras {
        prepared_spell: Some(Card(5450)),
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Black])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
