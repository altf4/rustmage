const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Choice {
        mask: 4 | 16,
        amount: 1,
    })],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[
        TAP,
        ActivatedAbility {
            program: &[Instruction::Mill(
                PlayerSet::Controller,
                MillAmount::Fixed(2),
            )],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
