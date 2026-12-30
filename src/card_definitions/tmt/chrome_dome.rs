// Direct typed behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                required_kinds: ARTIFACT_KIND,
                ..CreatureFilter::OTHER_YOURS
            }],
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(5)),
        one(TargetRule::Object(ObjectTarget {
            kinds: ARTIFACT_KIND,
            other: true,
            ..ObjectTarget::YOURS
        })),
        &[Instruction::CreateHastyCopyWithDelayedSacrifice],
    )],
    ..CardRules::EMPTY
};
