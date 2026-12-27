// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RememberCount(AmountValue::Stat(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 1,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            }))),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::RememberedCount),
            Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 1,
                toughness: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
