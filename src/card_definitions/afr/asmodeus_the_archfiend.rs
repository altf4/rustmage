const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        colored: [0, 0, 1, 0, 0, 0],
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceDrawWithLinkedFaceDownExile],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 3, 0, 0, 0],
                ..ABILITY.cost
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 7)],
            ..ABILITY
        },
        ActivatedAbility {
            program: &[
                Instruction::ReturnLinkedExileToHandRememberCount,
                Instruction::LoseLifeScaled(PlayerSet::Controller, AmountValue::MovedCount),
            ],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
