// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Spell), &[Instruction::Counter]),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 0,
        }],
        cost_alternative_guard: Some(StepGuard::Attacked),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
