// Typed implementation from the pinned Oracle and XMage sources.
const DAMAGE: AmountValue = AmountValue::Sum(&[
    AmountValue::Fixed(1),
    AmountValue::Multiple {
        value: &AmountValue::TargetNoncombatDamagedThisTurn(0),
        factor: 2,
    },
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 64)),
        &[
            Instruction::RememberCount(DAMAGE),
            Instruction::DamageScaled(AmountValue::RememberedCount),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    extras: &CardExtras {
        casualty: Some(CasualtySpec::Fixed(1)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
