pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::DiscardOneMatchingOr {
                filter: SearchFilter::Enchantment,
                otherwise: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
