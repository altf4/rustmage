const fn permanent(kinds: u8) -> TargetSpec {
    TargetSpec {
        rule: TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        min: 0,
        max: 1,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            permanent(16),
            permanent(1),
            permanent(32),
            permanent(64),
            permanent(2),
        ]),
        &[Instruction::ExileTargetsReplaceWithSharedTypes],
    ),
    ..CardRules::EMPTY
};
