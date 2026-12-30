pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec {
            filter: SearchFilter::BasicLand,
            maximum: 1,
            reveal: true,
            tapped: true,
            destination: SearchDestination::HandOrBattlefieldIfControlledLandNamed(
                Card::from_catalogue_id(4991),
            ),
        })],
    ),
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
