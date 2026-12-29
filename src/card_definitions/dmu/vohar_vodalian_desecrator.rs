const LOOT: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[
        Instruction::draw(1),
        Instruction::DiscardRememberKinds(PlayerSet::Controller, 1),
        Instruction::IfDiscardedKinds {
            kinds: INSTANT_OR_SORCERY,
            skip: 2,
        },
        Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
        Instruction::gain_life(1),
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
            targets: one(TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
            program: &[Instruction::GrantTargetedGraveyardCastWithExileReplacement],
            sorcery: true,
            ..LOOT
        },
    ],
    ..CardRules::EMPTY
};
