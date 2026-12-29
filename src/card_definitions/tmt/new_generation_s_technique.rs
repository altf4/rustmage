// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec {
            filter: SearchFilter::BasicLand,
            maximum: 2,
            destination: SearchDestination::Battlefield,
            tapped: true,
            reveal: true,
        })],
    ),
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(2, &[ChoiceColor::Green])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
