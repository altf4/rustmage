const COST: ActivationCost = ActivationCost::mana_and_tap(generic(1));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..COST
            },
            &[Instruction::gain_life(4)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost { life: 1, ..COST },
            &[Instruction::create_tokens(
                Card::from_catalogue_id(10344),
                1,
            )],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..COST
            },
            one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
            &[Instruction::RETURN_TO_HAND],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
                ..COST
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
