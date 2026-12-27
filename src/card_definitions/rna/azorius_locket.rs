const ACTIVATION: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
};

const fn hybrid(white: u32, blue: u32) -> ManaCost {
    ManaCost {
        colored: [white, blue, 0, 0, 0, 0],
        generic: 0,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: 3,
                amount: 1,
            })],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: hybrid(4, 0).colored,
                alternatives: &[hybrid(3, 1), hybrid(2, 2), hybrid(1, 3), hybrid(0, 4)],
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 2)],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
