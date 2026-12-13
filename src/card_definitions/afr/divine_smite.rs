pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 65,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Colors(4),
                skip: 2,
            },
            Instruction::Exile,
            Instruction::Skip(1),
            Instruction::PhaseOut(Subject::Targets),
        ],
    ),

    ..CardRules::EMPTY
};
