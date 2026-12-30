// Oracle and pinned XMage: choose the ETB mode before selecting its mode-specific target.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Target creature gets +1/+0 until end of turn and can't be blocked this turn.",
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 1, 0),
                Instruction::cannot_be_blocked(Subject::Targets),
            ],
        },
        SpellMode::untargeted("Surveil 2.", &[Instruction::surveil(2)]),
    ])])],
    ..CardRules::EMPTY
};
