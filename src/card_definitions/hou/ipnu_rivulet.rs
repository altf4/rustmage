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
                ChoiceColor::Blue,
                1,
            ))],
            ..COLORLESS
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                colored: [0, 1, 0, 0, 0, 0],
                mana_component: true,
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    subtype: Some("Desert"),
                    ..SacrificeFilter::ANY
                })),
                ..COLORLESS.cost
            },
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::mill(PlayerSet::Targeted, 4)],
            sorcery: false,
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
