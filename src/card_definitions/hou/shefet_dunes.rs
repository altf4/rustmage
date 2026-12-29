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
                ChoiceColor::White,
                1,
            ))],
            ..COLORLESS
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [2, 0, 0, 0, 0, 0],
                mana_component: true,
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    subtype: Some("Desert"),
                    ..SacrificeFilter::ANY
                })),
                ..COLORLESS.cost
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                1,
            )],
            sorcery: true,
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
