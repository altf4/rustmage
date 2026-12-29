pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::AnyPlayerDiscardedThisTurn,
            event: &TriggerCondition::EACH_END_STEP,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(6976), 1)],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black]))
            },
            &[Instruction::discard_from(
                PlayerSet::Opponent,
                AmountValue::Fixed(1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
