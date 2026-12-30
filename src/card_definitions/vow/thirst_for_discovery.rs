pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(3),
            Instruction::DiscardOneMatchingOr {
                filter: SearchFilter::BasicLand,
                otherwise: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
