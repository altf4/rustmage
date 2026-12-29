// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(5312), 1),
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 0),
        ],
    ),
    ..CardRules::EMPTY
};
