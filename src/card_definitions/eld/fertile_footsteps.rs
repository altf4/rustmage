pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Search(SearchSpec {
            filter: SearchFilter::BasicLand,
            maximum: 1,
            destination: SearchDestination::Battlefield,
            tapped: false,
            reveal: false,
        })],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10510)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
