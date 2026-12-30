pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::mill(PlayerSet::Targeted, 7)],
    ),
    ..CardRules::EMPTY
};
