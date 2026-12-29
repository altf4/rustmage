pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileGraveyardCreaturesUntilSourceLeaves {
            maximum_mana_value: 3,
        },
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
        },
        &[Instruction::GrantLinkedExileFreeCreatureAllowance],
    )],
    ..CardRules::EMPTY
};
