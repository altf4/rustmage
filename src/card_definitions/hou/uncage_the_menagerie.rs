// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchDifferentNamesCreaturesAtChosenX(
            SearchSpec {
                filter: SearchFilter::Creature,
                maximum: 0,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            },
        )],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
