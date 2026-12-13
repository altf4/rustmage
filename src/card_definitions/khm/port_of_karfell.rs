const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 1, 0, 0, 0, 0,
    ]))],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 1, 2, 0, 0, 0],
                generic: 3,
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(4)),
                Instruction::ChooseGraveyardCreatureReturnTapped,
            ],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
