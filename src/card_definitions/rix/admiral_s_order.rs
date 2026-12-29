// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::SPELL), &[Instruction::Counter]),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Blue])],
        cost_alternative_guard: Some(StepGuard::Attacked),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
