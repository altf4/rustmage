// Typed implementation from the pinned Oracle and XMage sources.
const TARGET: TargetRule = TargetRule::CREATURE_OR_PLANESWALKER;
const REDUCTION: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TARGET,
        predicate: &TargetPredicate::Colors(colors::BLUE),
    },
    discount: generic(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TARGET),
        &[Instruction::damage_amount(AmountValue::ChosenX)],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(REDUCTION)],
    }],
    extras: &CardExtras {
        uncounterable: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
