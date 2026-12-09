const CREATURES: &[BattlefieldFilter] = &[BattlefieldFilter {
    kinds: 1,
    relation: -1,
    nonland: false,
    tapped: None,
    without: Keywords::NONE,
    subtype: None,
    max_mana: u32::MAX,
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrowPermanentGroup {
                filters: CREATURES,
                power: -1,
                toughness: -1,
            },
            Instruction::GrowColoredPermanentGroup {
                filters: CREATURES,
                colors: 1 | 16,
                power: -2,
                toughness: -2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
