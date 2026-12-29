pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec {
            filter: SearchFilter::AnyOf(&[
                SearchFilter::BasicLand,
                SearchFilter::Subtype("Desert"),
            ]),
            maximum: 1,
            destination: SearchDestination::Top,
            tapped: false,
            reveal: true,
        }),
    ])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::grow(Subject::Targets, 1, 0)],
        )
    }],
    ..CardRules::EMPTY
};
