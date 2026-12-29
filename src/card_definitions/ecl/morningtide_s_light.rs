// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::BlinkGroupTappedUntilEndStep,
            Instruction::PreventPlayerDamageUntilNextTurn,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
