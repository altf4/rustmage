const MANA: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost::ZERO,
    &[Instruction::AddMana(ManaProduction::any_color(1))],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            ..MANA
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::FilteredCost {
                        action: CostAction::TapPermanents(1),
                        any: &[CostMatch::Legendary],
                    },
                    filter: SacrificeFilter::CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            ..MANA
        },
    ],
    ..CardRules::EMPTY
};
