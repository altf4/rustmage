// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::PermanentLeftBattlefieldThisTurn,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[
            Instruction::create_tokens(Card(5268), 1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(3),
                filter: SacrificeFilter {
                    subtype: Some("Rat"),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::TAP
        },
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::ReturnGraveyardNameTapped],
    )],
    ..CardRules::EMPTY
};
