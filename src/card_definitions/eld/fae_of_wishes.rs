pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardCards(printed_nonzero!(2)),
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    extras: &CardExtras {
        adventure_identity: Some("Fae of Wishes // Granted"),
        adventure_spell: Some(Card::from_catalogue_id(10402)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
