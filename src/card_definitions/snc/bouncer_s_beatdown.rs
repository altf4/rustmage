const RECIPIENT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1 | 64,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(RECIPIENT),
        &[
            Instruction::DamageScaled(AmountValue::GreatestCreaturePower(CreatureFilter {
                relation: 0,
                other: false,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            })),
            Instruction::ExileIfDiesThisTurn,
        ],
    ),
    extras: &CardExtras {
        target_cost_reduction: Some(&TargetSpellReduction {
            rule: TargetRule::Filtered {
                base: &RECIPIENT,
                predicate: &TargetPredicate::Colors(4),
            },
            discount: generic(2),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
