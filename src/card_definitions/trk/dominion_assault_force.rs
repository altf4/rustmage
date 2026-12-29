// Pinned Oracle and complete XMage class: modal entry choice.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Exile target card from a graveyard.",
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::EXILE],
        },
        SpellMode::untargeted("Surveil 1.", &[Instruction::surveil(1)]),
    ])])],
    ..CardRules::EMPTY
};
