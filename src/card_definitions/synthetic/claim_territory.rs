pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec {
            filter: SearchFilter::AllOf(&[
                SearchFilter::BasicLand,
                SearchFilter::Subtype("Forest"),
            ]),
            maximum: 2,
            destination: SearchDestination::BattlefieldThenHand { battlefield: 1 },
            tapped: true,
            reveal: true,
        })],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(468)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
