pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(5)),
            Instruction::may_recover_milled(MilledFilter::Permanent),
        ],
    ),
    ..CardRules::EMPTY
};
