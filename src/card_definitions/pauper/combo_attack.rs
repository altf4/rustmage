pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 0,
                    other: false,
                    nonland: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                    tapped: false,
                },
                min: 2,
                max: 2,
            },
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[Instruction::GroupPowerDamage {
            source: 0,
            recipient: 1,
        }],
    ),
    ..CardRules::EMPTY
};
