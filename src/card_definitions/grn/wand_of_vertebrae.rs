const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Mill(
                PlayerSet::Controller,
                MillAmount::Fixed(1),
            )],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                tap: true,
                exile_self: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::up_to(5, TargetRule::in_your_graveyard(0)),
            program: &[Instruction::ShuffleGraveyardTargets {
                library: ShuffleLibrary::Controller,
                cards_group: 0,
            }],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
