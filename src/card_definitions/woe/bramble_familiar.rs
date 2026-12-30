pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        ),
    ],
    extras: &CardExtras {
        adventure_identity: Some("Bramble Familiar // Fetch Quest"),
        adventure_spell: Some(Card(5202)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
