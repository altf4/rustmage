pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana_and_tap(ManaCost::RED)
        },
        &[Instruction::create_tokens(
            Card::from_catalogue_id(16010),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
