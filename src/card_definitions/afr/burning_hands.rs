pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 65,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Colors(16),
                skip: 2,
            },
            Instruction::Damage(6),
            Instruction::Skip(1),
            Instruction::Damage(2),
        ],
    ),

    ..CardRules::EMPTY
};
