const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 2)],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(3),
                    filter: SacrificeFilter {
                        subtype: Some("Treasure"),
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::draw(1)],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
