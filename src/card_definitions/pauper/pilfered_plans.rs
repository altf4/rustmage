pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::mill(PlayerSet::Targeted, 2),
            Instruction::draw(2),
        ],
    ),
    ..CardRules::EMPTY
};
