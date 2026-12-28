pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 12,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
        &[
            Instruction::PutOwnGraveyardTargetsOnTop,
            Instruction::ensure_army(Card::from_catalogue_id(15270)),
            Instruction::amass(&["Orc"], 2),
        ],
    ),
    ..CardRules::EMPTY
};
