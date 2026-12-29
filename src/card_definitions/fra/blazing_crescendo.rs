pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 3, 1),
            Instruction::exile_and_play_through_next_turn(1),
        ],
    ),
    ..CardRules::EMPTY
};
