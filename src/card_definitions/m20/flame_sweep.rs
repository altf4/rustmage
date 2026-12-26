const NONFLYING: BattlefieldFilter = BattlefieldFilter {
    kinds: 1,
    relation: -1,
    nonland: false,
    tapped: None,
    without: Keywords::FLYING,
    subtype: None,
    max_mana: u32::MAX,
};
const OPPOSING: BattlefieldFilter = BattlefieldFilter {
    relation: 1,
    without: Keywords::NONE,
    ..NONFLYING
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageBattlefield {
            filters: &[NONFLYING, OPPOSING],
            players: None,
            amount: 2,
        }],
    ),
    ..CardRules::EMPTY
};
