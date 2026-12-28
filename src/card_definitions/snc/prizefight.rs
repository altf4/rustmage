const fn creature(relation: i8) -> TargetSpec {
    TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1,
        relation,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    })
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[creature(0), creature(1)]),
        &[
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
            Instruction::create_tokens(Card(5302), 1),
        ],
    ),
    ..CardRules::EMPTY
};
