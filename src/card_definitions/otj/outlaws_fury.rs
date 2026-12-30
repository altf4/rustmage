pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 2, 0),
            Instruction::If {
                guard: StepGuard::Outlaw,
                skip: 1,
            },
            Instruction::exile_and_play_through_next_turn(1),
        ],
    ),
    ..CardRules::EMPTY
};
