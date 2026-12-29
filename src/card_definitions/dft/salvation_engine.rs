// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                required_kinds: ARTIFACT_KIND,
                ..CreatureFilter::OTHER_YOURS
            }],
            stats: Stats {
                power: 2,
                toughness: 2,
            },
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::up_to(1, TargetRule::in_your_graveyard(ARTIFACT_KIND)),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    activated: &[ActivatedAbility::crew::<6>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 6,
            toughness: 10,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
