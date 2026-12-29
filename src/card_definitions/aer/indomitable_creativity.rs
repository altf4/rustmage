// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::ARTIFACT_OR_CREATURE),
        &[
            Instruction::TargetsExactlyX,
            Instruction::DestroyTargetsRememberActualControllers,
            Instruction::ReplaceRememberedDestructionsFromLibraries(1 | 16),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
