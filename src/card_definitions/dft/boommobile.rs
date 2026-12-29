// Complete Oracle/XMage: activated-cost-only colored mana; X belongs to the exhaust header.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::any_color(4),
            quality: &ManaQuality::restricted(ManaRestriction::AbilityActivation),
        },
    )])],
    activated: &[
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
                one(TargetRule::Any),
                &[
                    Instruction::ActivationX,
                    Instruction::damage_amount(AmountValue::ChosenX),
                    Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                ],
            )
        },
        ActivatedAbility::crew::<2>(),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 5,
        }),
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
