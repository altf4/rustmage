pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                kinds: 1,
                tapped: true,
                ..ObjectTarget::ANY
            }),
        ),
        &[
            Instruction::TopLibrary,
            Instruction::May { skip: 1 },
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Dovin, Architect of Law",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
