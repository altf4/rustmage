const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    subtype: Some("Desert"),
                    ..SacrificeFilter::ANY
                })),
                ..COLORLESS.cost
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileGraveyard(PlayerSet::Each)],
            sorcery: false,
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
