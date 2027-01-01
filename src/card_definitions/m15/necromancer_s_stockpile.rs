pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        &[
            Instruction::draw(1),
            Instruction::IfPaidDiscardWasSubtype {
                subtype: "Zombie",
                skip: 1,
            },
            Instruction::create_tapped_tokens(Card::from_catalogue_id(5258), 1),
        ],
    )],
    ..CardRules::EMPTY
};
