// Directly authored from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 0,
            alternatives: &[],
            additional: None,
            mana_component: true,
            tap: false,
            sacrifice: false,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: None,
        },
        targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[
            Instruction::IfTargetCardKinds {
                group: 0,
                kinds: 1,
                skip: 4,
            },
            Instruction::ExileGraveTargets,
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::gain_life(1),
            Instruction::Skip(1),
            Instruction::ExileGraveTargets,
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
