const ALTERNATIVE: ManaCost = ManaCost {
    generic: 1,
    colored: [0, 0, 1, 0, 0, 0],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::IfPrintedManaAlternative {
                cost: ALTERNATIVE,
                paid: true,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::EXILE,
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(ALTERNATIVE)],
    }],
    ..CardRules::EMPTY
};
