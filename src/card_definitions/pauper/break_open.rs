pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                min_mana: 0,
                max_mana: u32::MAX,
                tapped: false,
            },
            predicate: &TargetPredicate::FaceDown,
        }),
        &[Instruction::TurnTargetFaceUp],
    ),
    ..CardRules::EMPTY
};
