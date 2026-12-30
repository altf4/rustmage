// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyardCards(7),
                    filter: SacrificeFilter {
                        other: true,
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black; 2]))
            },
            &[Instruction::ReturnSource(ReturnSpec::OWNER.tapped())],
        )
    }],
    ..CardRules::EMPTY
};
