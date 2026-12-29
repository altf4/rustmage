pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::may_recover_milled(MilledFilter::Permanent),
            Instruction::gain_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
