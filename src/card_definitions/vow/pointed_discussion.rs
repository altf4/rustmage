pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::LoseLife(PlayerSet::Controller, 2),
            Instruction::create_tokens(Card::from_catalogue_id(5346), 1),
        ],
    ),
    ..CardRules::EMPTY
};
