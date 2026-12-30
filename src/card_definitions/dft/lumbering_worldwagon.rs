// Complete pinned Oracle and XMage behavior, with actual card-specific outcome proof.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[
            Instruction::may(1),
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
        ],
    )],
    activated: &[ActivatedAbility::crew::<4>()],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(StatExpr {
                value: StatValue::CONTROLLER_LANDS,
                multiplier: 1,
                offset: 0,
            }),
            toughness: None,
        })],
    }],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 0,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
