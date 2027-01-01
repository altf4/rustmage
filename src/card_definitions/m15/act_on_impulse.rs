pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::exile_and_play_this_turn(3)],
    ),
    ..CardRules::EMPTY
};
