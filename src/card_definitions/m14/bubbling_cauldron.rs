const COST: ActivationCost = ActivationCost::mana_and_tap(generic(1));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..COST
            },
            &[Instruction::gain_life(4)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::FilteredCost {
                        action: CostAction::Sacrifice,
                        any: &[CostMatch::Name("Festering Newt")],
                    },
                    filter: SacrificeFilter::CREATURE,
                }),
                ..COST
            },
            &[Instruction::DrainLife {
                amount: AmountValue::Fixed(4),
                gain: DrainGain::LifeLost,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
