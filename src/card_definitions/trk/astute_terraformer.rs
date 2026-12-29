// Pinned Oracle and complete XMage class: only the generic activation cost is reduced.
const LAND_NAMES: StatValue = StatValue::DistinctNames(CountFilter::controlled(LAND_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: LAND_NAMES,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(6)),
            &[Instruction::grow(Subject::Source, 2, 2)],
        )
    }],
    ..CardRules::EMPTY
};
