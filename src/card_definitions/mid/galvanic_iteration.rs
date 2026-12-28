pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CopyNextInstantSorcery { ability: 0 }],
    ),
    // The delayed trigger retains this definition after the instant leaves the stack.
    triggers: &[TriggeredAbility::DELAYED_SPELL_COPY],
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 1, 0, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
