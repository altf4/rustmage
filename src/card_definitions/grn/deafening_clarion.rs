const DAMAGE: Instruction = Instruction::DamagePlayerCreatures {
    players: PlayerSet::Each,
    amount: 3,
};
const LIFELINK: Instruction = Instruction::GrantCreatures {
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    keywords: Keywords::LIFELINK,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 3 damage to each creature",
            targets: TargetPlan::NONE,
            program: &[DAMAGE],
        },
        SpellMode {
            text: "Creatures you control gain lifelink",
            targets: TargetPlan::NONE,
            program: &[LIFELINK],
        },
        SpellMode {
            text: "Choose both modes",
            targets: TargetPlan::NONE,
            program: &[DAMAGE, LIFELINK],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
