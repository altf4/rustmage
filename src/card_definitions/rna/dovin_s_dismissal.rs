pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                tapped: true,
                ..ObjectTarget::ANY
            }),
        ),
        &[
            Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
            Instruction::may(1),
            Instruction::SearchLibraryAndOrGraveyardToHand(SearchFilter::Name(
                "Dovin, Architect of Law",
            )),
        ],
    ),
    ..CardRules::EMPTY
};
