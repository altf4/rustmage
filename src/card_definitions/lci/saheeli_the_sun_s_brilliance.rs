// The copied artifact exception is copiable. The temporary haste is granted separately.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 1, 0, 1, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            other: true,
            ..ObjectTarget::YOURS
        })),
        program: &[Instruction::CreateTemporaryArtifactCopy],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
