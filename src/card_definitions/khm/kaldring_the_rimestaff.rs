const SNOW_GRAVE: TargetRule = TargetRule::Filtered {
    base: &TargetRule::in_your_graveyard(1 | 2 | 16 | 32 | 64 | 128),
    predicate: &TargetPredicate::Snow,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(SNOW_GRAVE),
        program: &[Instruction::GrantTargetedGraveyardPlayTapped],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};
