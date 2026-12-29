const NAMED_LANDS: StatValue = StatValue::DistinctNames(CountFilter::controlled(LAND_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING.union(Keywords::HEXPROOF),
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: NAMED_LANDS,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(10))
        },
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::damage(3),
            Instruction::SelectGroup(1),
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(3)),
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(3)),
        ],
    )],
    ..CardRules::EMPTY
};
