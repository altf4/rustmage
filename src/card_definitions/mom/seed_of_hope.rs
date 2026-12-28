// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
            Instruction::may_recover_milled(MilledFilter::Permanent),
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
