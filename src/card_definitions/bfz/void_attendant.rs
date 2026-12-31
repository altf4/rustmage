pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::PROCESS_EXILED),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
        },
        &[Instruction::create_tokens(Card(15990), 1)],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
