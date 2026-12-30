// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Put two +1/+1 counters on this creature.",
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                2,
            )],
        ),
        SpellMode {
            text: "Destroy target artifact or enchantment.",
            targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
        SpellMode::untargeted("You gain 4 life.", &[Instruction::gain_life(4)]),
    ])])],
    ..CardRules::EMPTY
};
