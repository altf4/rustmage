pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyard,
                    filter: SacrificeFilter::CREATURE,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            &[Instruction::create_tokens(Card(6979), 1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(2),
                    filter: SacrificeFilter {
                        subtype: Some("Saproling"),
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::gain_life(2), Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
