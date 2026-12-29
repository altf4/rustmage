const RECIPIENT: TargetRule = TargetRule::CREATURE_OR_PLANESWALKER;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(RECIPIENT),
        &[
            Instruction::damage_amount(AmountValue::GreatestCreaturePower(CreatureFilter::YOURS)),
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
                    predicate: &TargetPredicate::Colors(colors::BLACK),
                },
                discount: generic(2),
            },
        )],
    }],
    ..CardRules::EMPTY
};
