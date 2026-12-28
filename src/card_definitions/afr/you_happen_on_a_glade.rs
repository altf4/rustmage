pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Journey On",
            targets: TargetPlan::NONE,
            program: &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                2,
            ))],
        },
        SpellMode {
            text: "Make Camp",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Permanent,
            }),
            program: &[Instruction::ReturnToHand],
        },
    ]),

    ..CardRules::EMPTY
};
