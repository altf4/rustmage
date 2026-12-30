// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search_required(SearchSpec {
            filter: SearchFilter::Any,
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: false,
        })],
    ),
    extras: &CardExtras {
        casualty: Some(CasualtySpec::Fixed(3)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
