// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted("Scry 2.", &[Instruction::scry(2)]),
        SpellMode::untargeted("You gain 3 life.", &[Instruction::gain_life(3)]),
        SpellMode {
            text: "Exile another target creature you own. Return it under your control at the beginning of the next end step.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::OTHER_CREATURE,
                predicate: &TargetPredicate::OwnedByController,
            }),
            program: &[Instruction::BlinkUntilEndStep { under_owner: false }],
        },
    ])])],
    ..CardRules::EMPTY
};
