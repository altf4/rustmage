const GRAVEYARD_TYPES: StatValue = StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::at_least(GRAVEYARD_TYPES, 4),
                skip: 2,
            },
            Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            }),
            Instruction::Skip(1),
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Demon"),
                1,
            )),
        ],
    ),
    ..CardRules::EMPTY
};
