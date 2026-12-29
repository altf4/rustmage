pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]))
            },
            &[Instruction::CreateTokenSizedFromSourcePower {
                token: Card::from_catalogue_id(6971),
                multiplier: 3,
                keywords: Keywords::HASTE,
            }],
        )
    }],
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6965)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
