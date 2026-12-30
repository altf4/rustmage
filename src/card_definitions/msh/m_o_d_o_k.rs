// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OPPONENTS],
            stats: Stats {
                power: -1,
                toughness: -1,
            },
        }],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                life: 3,
                ..ActivationCost::ZERO
            },
            &[Instruction::connive(Subject::Source, 1)],
        )
    }],
    ..CardRules::EMPTY
};
