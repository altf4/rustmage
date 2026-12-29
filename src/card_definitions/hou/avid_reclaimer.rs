// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::AddMana(ManaProduction::Choice {
                mask: (1 << 1) | (1 << 4),
                amount: 1,
            }),
            Instruction::GainLifeIfControlsAny {
                filters: &[ControlledPermanentFilter {
                    all_kinds: PLANESWALKER_KIND,
                    legendary: false,
                    subtype: Some("Nissa"),
                }],
                amount: 2,
            },
        ],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
