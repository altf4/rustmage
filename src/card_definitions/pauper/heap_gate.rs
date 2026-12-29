pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter {
                        kinds: LAND_KIND,
                        subtype: Some("Gate"),
                        ..SacrificeFilter::OTHER_CREATURE
                    },
                }),
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::create_tokens(Card(5302), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
