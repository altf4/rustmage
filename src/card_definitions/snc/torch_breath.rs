// Typed implementation from the pinned Oracle and XMage sources.
const TARGET: TargetRule = object(1 | 64);
const REDUCTION: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TARGET,
        predicate: &TargetPredicate::Colors(2),
    },
    discount: generic(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TARGET),
        &[Instruction::DamageScaled(AmountValue::ChosenX)],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(0, REDUCTION)],
    }],
    extras: &CardExtras {
        target_cost_reduction: Some(&REDUCTION),
        uncounterable: true,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
