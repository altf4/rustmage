// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grow_group(BattlefieldGroup::ATTACKERS, 2, 0)],
    ),
    ..CardRules::EMPTY
};
