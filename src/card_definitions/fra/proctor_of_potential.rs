// Directly authored from complete pinned Oracle and XMage; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SELF_OR_YOUR_CREATURE_ENTERS,
        &[Instruction::surveil(1)],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::ScriedOrSurveilledThisTurn,
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Blue],
            )),
            &[Instruction::ReturnSource(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
