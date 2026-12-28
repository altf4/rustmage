const BLACK: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 1, 0, 0, 0,
    ]))],
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    exhaust: false,
    cycling: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtype("Swamp"),
    activated: &[
        BLACK,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                colored: [0, 0, 2, 0, 0, 0],
                mana_component: true,
                ..BLACK.cost
            },
            program: &[
                Instruction::draw(1),
                Instruction::LoseLife(
                    PlayerSet::Controller,
                    AmountValue::Stat(StatValue::ControllerHandSize),
                ),
            ],
            ..BLACK
        },
    ],
    ..CardRules::EMPTY
};
