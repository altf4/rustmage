const REDUCTION: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TargetRule::YOUR_CREATURE,
        predicate: &TargetPredicate::Legendary,
    },
    discount: ManaCost {
        colored: [0; 6],
        generic: 2,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::opposing_permanent(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
        ]),
        &[Instruction::PowerDamage {
            sources: &[0],
            recipients: CreaturePowerDamageRecipients::TargetGroup(1),
            factor: 2,
        }],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(REDUCTION)],
    }],
    ..CardRules::EMPTY
};
