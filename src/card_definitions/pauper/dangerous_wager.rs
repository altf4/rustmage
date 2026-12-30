pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::discard_hand(PlayerSet::Controller),
            Instruction::draw(2),
        ],
    ),
    ..CardRules::EMPTY
};
