pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            min: 0,
            max: 2,
            rule: TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    nonland: false,
                    tapped: false,
                    other: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::HasCycling,
            },
        }),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};
