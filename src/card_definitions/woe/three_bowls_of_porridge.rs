// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            generic: 2,
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Deal 2 damage to target creature",
                    targets: one(TargetRule::CREATURE),
                    program: &[Instruction::damage(2)],
                },
                SpellMode {
                    text: "Tap target creature",
                    targets: one(TargetRule::CREATURE),
                    program: &[Instruction::Tap(Subject::Targets)],
                },
                SpellMode {
                    text: "Sacrifice this artifact and gain 3 life",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::SacrificeSource, Instruction::gain_life(3)],
                },
            ],
            selection: ModeSelection::Once,
        }],
    }],
    ..CardRules::EMPTY
};
