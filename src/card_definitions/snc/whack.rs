// Typed implementation from the pinned Oracle and XMage sources.
const REDUCTION: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::Colors(1),
    },
    discount: generic(3),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: -4,
            toughness: -4,
        }],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(0, REDUCTION)],
    }],
    extras: &CardExtras {
        target_cost_reduction: Some(&REDUCTION),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
