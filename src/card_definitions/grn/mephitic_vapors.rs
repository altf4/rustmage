pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::CREATURES, -1, -1),
            Instruction::surveil(2),
        ],
    ),
    ..CardRules::EMPTY
};
