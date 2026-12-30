pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::surveil(1)])],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter::CREATURE,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            &[Instruction::ReturnSource(ReturnSpec::OWNER.tapped())],
        )
    }],
    ..CardRules::EMPTY
};
