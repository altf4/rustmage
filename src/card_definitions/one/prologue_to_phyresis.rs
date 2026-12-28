pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AddPoison(PlayerSet::Opponent, 1),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
