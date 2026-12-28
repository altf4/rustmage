const COLORLESS: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 0, 1,
    ]))],
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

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
            targets: one(TargetRule::creature_you_control()),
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
