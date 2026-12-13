const fn optional_graveyard_card(kinds: u8) -> TargetSpec {
    TargetSpec {
        rule: TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds,
            relation: 0,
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
            optional_graveyard_card(16),
            optional_graveyard_card(32),
            optional_graveyard_card(8),
            optional_graveyard_card(4),
            optional_graveyard_card(64),
        ]),
        &[
            Instruction::ReturnAllTargetsToHand,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
