pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 3),
            Instruction::may_return_from_graveyard(CREATURE_KIND | LAND_KIND),
        ],
    ),
    ..CardRules::EMPTY
};
