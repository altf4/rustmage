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
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 1, 0, 0, 0,
            ]))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::SacrificedToughness,
            )],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
