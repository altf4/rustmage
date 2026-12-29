// Directly authored from complete pinned Oracle and XMage sources; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyard,
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Black]))
            },
            &[Instruction::ReturnSource(
                ReturnSpec::YOUR_CONTROL
                    .tapped()
                    .with_counter(CounterKind::PlusOne, 1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
