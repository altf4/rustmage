// Complete frozen Oracle and pinned Java; counter additions use ordinary replacement events.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [0; 6],
            generic: 0,
            alternatives: &[],
            additional: None,
            mana_component: false,
            tap: true,
            sacrifice: false,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: None,
        },
        targets: one(TargetRule::Union(&[
            TargetRule::PLAYER,
            TargetRule::PERMANENT,
        ])),
        program: &[Instruction::AddOneOfEachCounterKind],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
