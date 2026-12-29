pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::damage_players(PlayerSet::Each, 2),
        ],
    ),
    ..CardRules::EMPTY
};
