const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..COLORLESS.cost
            },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::ExileTargetsLinkedToSource],
            ..COLORLESS
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                sacrifice: true,
                ..COLORLESS.cost
            },
            program: &[Instruction::ReturnLinkedExiledCreaturesToBattlefield],
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
