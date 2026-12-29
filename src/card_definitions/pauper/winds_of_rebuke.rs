pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::mill(PlayerSet::Each, 2),
        ],
    ),
    ..CardRules::EMPTY
};
