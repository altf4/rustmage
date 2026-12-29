const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                life: 1,
                ..COLORLESS.cost
            },
            program: &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                1,
            ))],
            ..COLORLESS
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 0, 2, 0, 0],
                mana_component: true,
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    subtype: Some("Desert"),
                    ..SacrificeFilter::ANY
                })),
                ..COLORLESS.cost
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::Opponent, 2)],
            sorcery: false,
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
