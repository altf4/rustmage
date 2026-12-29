pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                    tapped: false,
                },
                predicate: &TargetPredicate::Subtype("Werewolf"),
            },
            min: 0,
            max: 1,
        }),
        &[
            Instruction::TransformTarget,
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::TRAMPLE),
        ],
    ),
    ..CardRules::EMPTY
};
