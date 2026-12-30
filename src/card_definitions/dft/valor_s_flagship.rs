// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::LIFELINK),
    activated: &[
        ActivatedAbility::crew::<3>(),
        ActivatedAbility::cycling_with(
            ManaCost::with_symbols(2, &[ChoiceColor::White]),
            &[Instruction::ActivationX, Instruction::draw(1)],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCycled,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5422),
            amount: AmountValue::ChosenX,
            tapped: false,
        }],
    )],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 7,
            toughness: 7,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
