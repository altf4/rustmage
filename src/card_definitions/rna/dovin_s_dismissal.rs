pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: -1,
                other: false,
                nonland: false,
                tapped: true,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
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
