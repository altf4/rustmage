const VEHICLE: SearchSpec = SearchSpec::reveal_to_hand(SearchFilter::Subtype("Vehicle"), 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfCastFromGraveyard { skip: 2 },
            Instruction::search(SearchSpec {
                destination: SearchDestination::Battlefield,
                ..VEHICLE
            }),
            Instruction::Skip(1),
            Instruction::search(VEHICLE),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::White; 3])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
