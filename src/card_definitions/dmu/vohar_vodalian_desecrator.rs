const LOOT: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[
        Instruction::Draw(PlayerSet::Controller, 1),
        Instruction::DiscardRememberKinds(PlayerSet::Controller, 1),
        Instruction::IfDiscardedKinds {
            kinds: 4 | 8,
            skip: 2,
        },
        Instruction::LoseLife(PlayerSet::Opponent, 1),
        Instruction::GainLife(PlayerSet::Controller, 1),
    ],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[
        LOOT,
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 4 | 8,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            program: &[Instruction::GrantTargetedGraveyardCastWithExileReplacement],
            sorcery: true,
            ..LOOT
        },
    ],
    ..CardRules::EMPTY
};
