pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grow_group(BattlefieldGroup::ATTACKERS, 2, 0)],
    ),
    ..CardRules::EMPTY
};
