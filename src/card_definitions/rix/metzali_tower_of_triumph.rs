// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: 31,
                amount: 1,
            })],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                colored: [0, 0, 0, 1, 0, 0],
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::damage_players(PlayerSet::Opponent, 2)],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                colored: [1, 0, 0, 0, 0, 0],
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::DestroyRandomCreatureThatAttackedThisTurn],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
