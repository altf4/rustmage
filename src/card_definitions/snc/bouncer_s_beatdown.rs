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
            Instruction::DamageScaled(AmountValue::GreatestCreaturePower(CreatureFilter::YOURS)),
            Instruction::ExileIfDiesThisTurn,
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(
            TargetSpellReduction {
                rule: TargetRule::Filtered {
                    base: &RECIPIENT,
                    predicate: &TargetPredicate::Colors(4),
                },
                discount: generic(2),
            },
        )],
    }],
    ..CardRules::EMPTY
};
