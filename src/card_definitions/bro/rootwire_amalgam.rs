pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]))
                .with_self_sacrifice(),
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
