pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CopyNextInstantSorcery { ability: 0 }],
    ),
    // The delayed trigger retains this definition after the instant leaves the stack.
    triggers: &[TriggeredAbility::DELAYED_SPELL_COPY],
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Blue, ChoiceColor::Red],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
