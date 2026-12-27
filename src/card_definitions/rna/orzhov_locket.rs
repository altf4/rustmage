const TAP: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    exhaust: false,
    cycling: false,
    once_per_turn: false,
};
const fn hybrid(white: u32, black: u32) -> ManaCost {
    ManaCost {
        colored: [white, 0, black, 0, 0, 0],
        generic: 0,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: 5,
                amount: 1,
            })],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [4, 0, 0, 0, 0, 0],
                alternatives: &[hybrid(3, 1), hybrid(2, 2), hybrid(1, 3), hybrid(0, 4)],
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 2)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
