pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::opposing_permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        program: &[Instruction::damage_amount(AmountValue::Multiple {
            value: &AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Vehicle"),
                ..CountFilter::controlled(0)
            })),
            factor: 2,
        })],
    }],
    activated: &[ActivatedAbility::crew::<4>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
