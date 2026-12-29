// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::If {
                guard: StepGuard::PermanentLeftBattlefieldThisTurn,
                skip: 2,
            },
            Instruction::DestroyTargetsAtMostManaValue(AmountValue::Fixed(4)),
            Instruction::Skip(1),
            Instruction::DestroyTargetsAtMostManaValue(AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};
