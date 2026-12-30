pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grant_group(
            BattlefieldGroup::ATTACKERS,
            Keywords::FIRST_STRIKE,
        )],
    ),
    ..CardRules::EMPTY
};
