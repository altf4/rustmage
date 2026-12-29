// Complete Oracle body authored from the paired pinned XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5310),
            amount: AmountValue::DamageEventAmount,
            tapped: false,
        }],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(10),
                filter: SacrificeFilter {
                    other: true,
                    subtype: Some("Elf"),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::TAP
        },
        &[
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(10)),
            Instruction::gain_life(10),
        ],
    )],
    ..CardRules::EMPTY
};
