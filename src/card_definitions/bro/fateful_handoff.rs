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
        target(1 | 16, 0),
        &[
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::TargetPermanentManaValue(0),
            ),
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Opponent,
            },
        ],
    ),
    ..CardRules::EMPTY
};
