// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::Modal {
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
                SpellMode::untargeted(
                    "Sacrifice this artifact and gain 3 life",
                    &[Instruction::SacrificeSource, Instruction::gain_life(3)],
                ),
            ],
            selection: ModeSelection::Once,
        }],
    )],
    ..CardRules::EMPTY
};
