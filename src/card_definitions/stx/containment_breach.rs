pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 48,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: 2,
                skip: 3,
            },
            Instruction::Destroy,
            Instruction::create_tokens(Card::from_catalogue_id(8985), 1),
            Instruction::Skip(1),
            Instruction::Destroy,
        ],
    ),
    ..CardRules::EMPTY
};
