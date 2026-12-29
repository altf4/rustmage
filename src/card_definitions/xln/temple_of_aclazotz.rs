const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Black,
                1,
            ))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::TAP
            },
            program: &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::SacrificedToughness,
            )],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
