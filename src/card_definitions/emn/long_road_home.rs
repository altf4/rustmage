// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::BlinkUntilEndStepWithCounter {
            counter: CounterKind::PlusOne,
            actual_exile_only: true,
        }],
    ),
    ..CardRules::EMPTY
};
