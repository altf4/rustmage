pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap(&[Instruction::mill(PlayerSet::Controller, 1)]),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::ExileControlledOrGraveyard,
                        filter: SacrificeFilter {
                            kinds: LAND_KIND,
                            subtype: Some("Island"),
                            ..SacrificeFilter::OTHER_CREATURE
                        },
                    }),
                    exile_self: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue]))
                },
                &[Instruction::ReturnCraftedSourceTransformed],
            )
        },
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
