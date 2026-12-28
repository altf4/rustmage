pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(4),
            Instruction::DiscardOneMatchingOr {
                filter: SearchFilter::Kinds(4 | 8),
                otherwise: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
