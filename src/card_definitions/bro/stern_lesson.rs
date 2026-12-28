pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::Discard(PlayerSet::Controller, 1),
            Instruction::create_tapped_tokens(Card(6972), 1),
        ],
    ),

    ..CardRules::EMPTY
};
