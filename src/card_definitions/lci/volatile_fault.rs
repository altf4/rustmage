const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::colorless(1))],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(1))
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::opposing_permanent(LAND_KIND),
                predicate: &TargetPredicate::Nonbasic,
            }),
            program: &[
                Instruction::DestroyLandThenControllerMaySearch,
                Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
            ],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
