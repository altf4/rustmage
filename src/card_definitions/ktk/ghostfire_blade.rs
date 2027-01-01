pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(Stats {
            power: 2,
            toughness: 2,
        })],
    }],
    extras: &CardExtras {
        activation_target_reductions: &[(
            0,
            TargetActivationReduction {
                rule: TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(0)),
                },
                generic: 2,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
