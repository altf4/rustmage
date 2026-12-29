pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost::with_symbols(
                1,
                &[ChoiceColor::Black, ChoiceColor::Black, ChoiceColor::Green],
            ),
            x_symbols: 0,
            targets: TargetPlan::NONE,
            program: &[Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            })],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
