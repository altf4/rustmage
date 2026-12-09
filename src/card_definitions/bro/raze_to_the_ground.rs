const fn target(kinds: u8, relation: i8) -> TargetPlan {
    TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds,
        relation,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }))
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        target(16, -1),
        &[
            Instruction::IfTargetManaValueAtMost {
                maximum: 1,
                skip: 3,
            },
            Instruction::Destroy,
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::Skip(1),
            Instruction::Destroy,
        ],
    ),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
