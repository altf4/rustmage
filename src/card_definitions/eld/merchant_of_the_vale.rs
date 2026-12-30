pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
        },
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        adventure_identity: Some("Merchant of the Vale // Haggle"),
        adventure_spell: Some(Card(10494)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
