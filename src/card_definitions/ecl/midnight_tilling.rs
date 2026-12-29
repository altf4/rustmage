pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::may_recover_milled(MilledFilter::Permanent),
        ],
    ),
    ..CardRules::EMPTY
};
