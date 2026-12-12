const RED_TARGET: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::Colors(8),
    },
    discount: generic(2),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[
            Instruction::Damage(4),
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(0, RED_TARGET)],
    }],
    extras: &CardExtras {
        target_cost_reduction: Some(&RED_TARGET),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
