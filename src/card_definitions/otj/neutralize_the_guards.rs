// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::grow_group(BattlefieldGroup::TARGET_PLAYERS_CREATURES, -1, -1),
            Instruction::surveil(2),
        ],
    ),
    ..CardRules::EMPTY
};
