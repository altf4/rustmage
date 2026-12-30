// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -1, -1),
            Instruction::create_tokens(Card::from_catalogue_id(5323), 1),
        ],
    ),
    ..CardRules::EMPTY
};
