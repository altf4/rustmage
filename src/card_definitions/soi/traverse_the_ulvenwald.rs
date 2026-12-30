pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                skip: 2,
            },
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Kinds(CREATURE_KIND | LAND_KIND),
                1,
            )),
            Instruction::Skip(1),
            Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::BasicLand, 1)),
        ],
    ),
    ..CardRules::EMPTY
};
